#!/usr/bin/env bash
# Build and replay the jar with the JDK already installed on the real runner.
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ -n "${RUNNER_ARCH:-}" ]]; then
  jdk_variable="JAVA_HOME_25_${RUNNER_ARCH}"
  export JAVA_HOME="${!jdk_variable:?The runner needs its preinstalled JDK 25}"
  # Windows gives a "C:\..." path; PATH cannot hold it, so convert it to a bash path first.
  if command -v cygpath >/dev/null 2>&1; then JAVA_HOME="$(cygpath -u "$JAVA_HOME")"; fi
  export PATH="$JAVA_HOME/bin:$PATH"
fi
case "${1:-}" in
  package)
    mvn --batch-mode --no-transfer-progress -f java/pom.xml verify
    ;;
  replay)
    mkdir -p target/java-ci/test
    version=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml)
    javac --release 22 -Xlint:all -Werror -cp "java/target/ricemath-finite-math-${version}.jar" \
      -d target/java-ci/test $(find java/src/test/java -name '*.java' | sort)
    separator=:
    if [[ "${RUNNER_OS:-}" == Windows ]]; then separator=';'; fi
    classpath="java/target/ricemath-finite-math-${version}.jar${separator}target/java-ci/test"
    unset RICEMATH_FINITE_MATH_LIB LD_LIBRARY_PATH DYLD_LIBRARY_PATH JAVA_TOOL_OPTIONS JDK_JAVA_OPTIONS _JAVA_OPTIONS
    for test in ReplayTest LinearProgrammingTest ErrorTest ThreadTest CoverageTest JarTest PackagingTest; do
      args=()
      if [[ "$test" == PackagingTest ]]; then args+=(all-platforms); fi
      java --enable-native-access=ALL-UNNAMED -Djava.library.path= -cp "$classpath" "com.ricemath.finitemath.$test" ${args[@]+"${args[@]}"}
    done
    ;;
  *) echo 'usage: bash java/ci.sh package|replay' >&2; exit 1 ;;
esac
