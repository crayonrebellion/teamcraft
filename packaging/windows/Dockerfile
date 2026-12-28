# Runs Windows programs for ARM on a Mac. The script test.sh uses it for the Windows tests.
# This file is the same in Glimmerdeep, Loose Threads, and Speeders.
# Debian 13 has Wine 10, and that version cannot start on this processor. Debian 14 has a newer Wine.
FROM debian:forky-slim
RUN apt-get update && apt-get install -y --no-install-recommends wine wine64
ENV WINEDEBUG=-all WINEPREFIX=/wine
RUN wineboot --init && wineserver --wait
COPY run-tests.sh /run-tests.sh
CMD ["bash", "/run-tests.sh", "/tests"]
