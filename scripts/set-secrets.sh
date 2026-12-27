#!/bin/zsh
# Stores the secrets for the release workflow in the GitHub repository. You run this script yourself.
# It uses the vucetica account and does not change the active gh account.
# It asks for each value, checks it, and never writes it to a file or to the screen.
set -euo pipefail
cd "${0:A:h}/.."
team=8594MRU6A8
GH_TOKEN=$(gh auth token --user vucetica) || { echo "Sign in first: gh auth login --hostname github.com --web" >&2; exit 1; }
export GH_TOKEN
repo=$(gh repo view --json nameWithOwner --jq .nameWithOwner) || { echo "This folder has no GitHub repository yet." >&2; exit 1; }
echo "The secrets go to the repository $repo."

put() { printf %s "$2" | gh secret set "$1" -R "$repo"; }

ask_file() {  # <question>; the result is in $file
    while true; do
        read "file?$1 (drag the file here, or press Return to skip): "
        file=${${(Q)file}%% }
        [[ -z "$file" || -f "$file" ]] && return
        echo "  This file does not exist."
    done
}

ask_file "App Store Connect API key, AuthKey_XXXX.p8"
if [[ -n "$file" ]]; then
    grep -q "BEGIN PRIVATE KEY" "$file" || { echo "  This is not an API key file." >&2; exit 1; }
    guess=${${file:t:r}#AuthKey_}
    read "key?  Key ID [$guess]: "
    read "issuer?  Issuer ID: "
    [[ "$issuer" =~ '^[0-9a-fA-F-]{36}$' ]] || { echo "  An issuer ID has 36 characters." >&2; exit 1; }
    put ASC_KEY_ID "${key:-$guess}"
    put ASC_ISSUER_ID "$issuer"
    put ASC_KEY_BASE64 "$(base64 -i "$file")"
fi

ask_file "Developer ID Application certificate, as a .p12 file"
if [[ -n "$file" ]]; then
    read -s "password?  Password of this file: "; echo
    subject=$(P12_PASSWORD="$password" openssl pkcs12 -in "$file" -passin env:P12_PASSWORD -nokeys -clcerts -legacy 2>/dev/null | openssl x509 -noout -subject 2>/dev/null) ||
    subject=$(P12_PASSWORD="$password" openssl pkcs12 -in "$file" -passin env:P12_PASSWORD -nokeys -clcerts 2>/dev/null | openssl x509 -noout -subject 2>/dev/null) ||
        { echo "  The password is wrong, or this is not a .p12 file. The certificate was not stored." >&2; exit 1; }
    [[ "$subject" == *"Developer ID Application"* && "$subject" == *"$team"* ]] || { echo "  This is a different certificate: $subject" >&2; exit 1; }
    put DEVID_CERT_BASE64 "$(base64 -i "$file")"
    put DEVID_CERT_PASSWORD "$password"
fi

echo; echo "The repository now has these secrets:"; gh secret list -R "$repo"
