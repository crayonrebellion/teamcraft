# Runs Windows programs on a Mac. The script test.sh uses it for the Windows tests.
# This file is the same in Glimmerdeep, Loose Threads, and Speeders.
# check=skip=FromPlatformFlagConstDisallowed
FROM --platform=linux/amd64 debian:trixie-slim
RUN apt-get update && apt-get install -y --no-install-recommends wine wine64
ENV WINEDEBUG=-all WINEPREFIX=/wine
RUN wineboot --init && wineserver --wait
COPY run-tests.sh /run-tests.sh
CMD ["bash", "/run-tests.sh", "/tests"]
