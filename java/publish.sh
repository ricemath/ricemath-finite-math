#!/usr/bin/env bash
# Only the tag-guarded job in the maven-central environment invokes this script.
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ "${GITHUB_EVENT_NAME:-}" != push || "${GITHUB_REF:-}" != refs/tags/v* ]]; then
  echo 'Maven Central publication requires a pushed v* tag.' >&2
  exit 1
fi
for variable in MAVEN_CENTRAL_USERNAME MAVEN_CENTRAL_PASSWORD MAVEN_GPG_KEY MAVEN_GPG_PASSPHRASE; do
  if [[ -z "${!variable:-}" ]]; then
    echo "::error::Set the $variable secret in the maven-central environment before publishing." >&2
    exit 1
  fi
done
version=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml)
[[ "$GITHUB_REF" == "refs/tags/v$version" ]] || { echo 'Tag and Cargo version differ.' >&2; exit 1; }
# Read the authoritative repository, not an eventually indexed search service.
status=$(python3 - "$version" <<'PY'
import sys
import urllib.error
import urllib.request
url = ('https://repo.maven.apache.org/maven2/com/ricemath/ricemath-finite-math/'
       + sys.argv[1] + '/ricemath-finite-math-' + sys.argv[1] + '.pom')
try:
    with urllib.request.urlopen(urllib.request.Request(url, method='HEAD'), timeout=30) as response:
        print(response.status)
except urllib.error.HTTPError as error:
    if error.code != 404:
        raise
    print(404)
PY
)
if [[ "$status" == 200 ]]; then
  echo "Maven Central already holds $version; nothing to publish."
  exit 0
fi
[[ "$status" == 404 ]] || { echo "Unexpected Maven Central response: $status" >&2; exit 1; }
jdk_variable="JAVA_HOME_25_${RUNNER_ARCH}"
export JAVA_HOME="${!jdk_variable:?The runner needs its preinstalled JDK 25}"
export PATH="$JAVA_HOME/bin:$PATH"
# Settings are streamed, never saved; credentials remain environment references.
mvn --batch-mode --no-transfer-progress --settings /dev/stdin -f java/pom.xml -Pcentral deploy <<'XML'
<settings xmlns="http://maven.apache.org/SETTINGS/1.2.0">
  <servers><server><id>central</id>
    <username>${env.MAVEN_CENTRAL_USERNAME}</username>
    <password>${env.MAVEN_CENTRAL_PASSWORD}</password>
  </server></servers>
</settings>
XML
