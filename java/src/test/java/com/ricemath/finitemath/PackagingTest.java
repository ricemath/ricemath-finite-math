package com.ricemath.finitemath;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;
import javax.xml.XMLConstants;
import javax.xml.parsers.DocumentBuilderFactory;
import org.w3c.dom.Document;
import org.w3c.dom.Element;

/** Checks release metadata and the tag-only Maven workflow without network access. */
public final class PackagingTest {
    private PackagingTest() {
    }

    private static void require(boolean condition, String message) {
        if (!condition) {
            throw new AssertionError(message);
        }
    }

    private static String text(Element parent, String tag) {
        var nodes = parent.getElementsByTagName(tag);
        require(nodes.getLength() > 0, "missing pom field: " + tag);
        String value = nodes.item(0).getTextContent().strip();
        require(!value.isEmpty(), "empty pom field: " + tag);
        return value;
    }

    private static void checkPublishRejection(String event, String ref, String expected) throws Exception {
        ProcessBuilder builder = new ProcessBuilder("bash", "java/publish.sh").redirectErrorStream(true);
        builder.environment().put("GITHUB_EVENT_NAME", event);
        builder.environment().put("GITHUB_REF", ref);
        for (String name : List.of("MAVEN_CENTRAL_USERNAME", "MAVEN_CENTRAL_PASSWORD",
                "MAVEN_GPG_KEY", "MAVEN_GPG_PASSPHRASE")) {
            builder.environment().remove(name);
        }
        Process process = builder.start();
        if (!process.waitFor(10, java.util.concurrent.TimeUnit.SECONDS)) {
            process.destroyForcibly();
            throw new AssertionError("publication preflight timed out");
        }
        String output = new String(process.getInputStream().readAllBytes(), java.nio.charset.StandardCharsets.UTF_8);
        require(process.exitValue() != 0 && output.contains(expected), "publication preflight: " + output);
    }

    /**
     * Checks the POM and workflow in the repository root.
     *
     * @param args {@code all-platforms} to also check the five bundled resources
     * @throws Exception when metadata is malformed or cannot be read
     */
    public static void main(String[] args) throws Exception {
        var factory = DocumentBuilderFactory.newInstance();
        factory.setFeature("http://apache.org/xml/features/disallow-doctype-decl", true);
        factory.setAttribute(XMLConstants.ACCESS_EXTERNAL_DTD, "");
        factory.setAttribute(XMLConstants.ACCESS_EXTERNAL_SCHEMA, "");
        Document document = factory.newDocumentBuilder().parse(Path.of("java/pom.xml").toFile());
        Element project = document.getDocumentElement();
        require(text(project, "groupId").equals("com.ricemath"), "groupId");
        require(text(project, "artifactId").equals("ricemath-finite-math"), "artifactId");
        String version = text(project, "version");
        String cargo = Files.readString(Path.of("Cargo.toml"));
        require(cargo.contains("\nversion = \"" + version + "\"\n"), "POM/Cargo version mismatch");
        for (String field : List.of("name", "description", "url", "developers", "scm")) {
            text(project, field);
        }
        require(text(project, "url").equals("https://ricemath.com"), "project URL");
        var licenses = project.getElementsByTagName("license");
        require(licenses.getLength() == 2, "two licenses required");
        require(text((Element) licenses.item(0), "name").equals("MIT"), "MIT license");
        require(text((Element) licenses.item(1), "name").equals("Apache-2.0"), "Apache license");
        for (int i = 0; i < licenses.getLength(); i++) {
            text((Element) licenses.item(i), "url");
        }
        require(project.getElementsByTagName("dependency").getLength() == 0, "no dependencies");
        String pom = Files.readString(Path.of("java/pom.xml"));
        for (String goal : List.of("jar-no-fork", "<goal>jar</goal>", "maven-gpg-plugin",
                "central-publishing-maven-plugin")) {
            require(pom.contains(goal), "missing publication component: " + goal);
        }
        Element developer = (Element) project.getElementsByTagName("developer").item(0);
        text(developer, "name");
        Element scm = (Element) project.getElementsByTagName("scm").item(0);
        for (String field : List.of("connection", "developerConnection", "url")) {
            text(scm, field);
        }
        if (args.length > 0 && args[0].equals("all-platforms")) {
            for (String resource : List.of(
                    "linux-x86_64/libricemath_finite_math_capi.so",
                    "linux-aarch64/libricemath_finite_math_capi.so",
                    "macos-x86_64/libricemath_finite_math_capi.dylib",
                    "macos-aarch64/libricemath_finite_math_capi.dylib",
                    "windows-x86_64/ricemath_finite_math_capi.dll")) {
                require(FiniteMath.class.getResource("/native/" + resource) != null,
                        "jar is missing " + resource);
            }
        }
        String workflow = Files.readString(Path.of(".github/workflows/maven.yml"));
        require(workflow.contains("tags: ['v*']"), "v tag trigger");
        require(workflow.contains("workflow_dispatch:"), "manual build trigger");
        String publish = workflow.split("\n  publish:\n", 2)[1];
        require(publish.contains("    if: github.event_name == 'push' && startsWith(github.ref, 'refs/tags/v')\n"),
                "tag-only publish guard");
        require(publish.contains("environment: maven-central"), "publication environment");
        require(publish.contains("needs: replay"), "publication requires all platform replays");
        require(publish.contains("bash java/publish.sh"), "publication preflight");
        for (String line : workflow.lines().toList()) {
            if (line.contains("uses:")) {
                require(line.matches("\\s*- uses: [A-Za-z0-9_-]+/[A-Za-z0-9_-]+@[0-9a-f]{40} # .+"),
                        "action must be pinned: " + line);
                require(!line.contains("ricemath/"), "no external reusable workflow");
            }
        }
        String cRelease = Files.readString(Path.of(".github/workflows/c-release.yml"));
        var targets = java.util.regex.Pattern.compile("- target: (\\S+)\\s+os: (\\S+)").matcher(cRelease);
        java.util.Set<String> seen = new java.util.TreeSet<>();
        while (targets.find()) {
            if (!seen.add(targets.group(1) + " " + targets.group(2)) || targets.group(1).equals("aarch64-pc-windows-msvc")) {
                continue; // level builds repeat a runner; Windows on ARM64 has no Java library yet
            }
            require(workflow.contains("- target: " + targets.group(1) + "\n            os: " + targets.group(2)),
                    "missing real runner: " + targets.group(1));
        }
        require(seen.size() == 6, "five C platforms");
        String script = Files.readString(Path.of("java/publish.sh"));
        for (String required : List.of("MAVEN_CENTRAL_USERNAME", "MAVEN_CENTRAL_PASSWORD",
                "MAVEN_GPG_KEY", "MAVEN_GPG_PASSPHRASE", "method='HEAD'",
                "if error.code != 404", "if [[ \"$status\" == 200 ]]", "exit 0",
                "--settings /dev/stdin")) {
            require(script.contains(required), "missing publication preflight: " + required);
        }
        checkPublishRejection("workflow_dispatch", "refs/tags/v" + version, "requires a pushed v* tag");
        checkPublishRejection("push", "refs/heads/main", "requires a pushed v* tag");
        checkPublishRejection("push", "refs/tags/v" + version, "MAVEN_CENTRAL_USERNAME secret");
        System.out.println("PackagingTest ok: metadata, version, actions, platforms, tag boundary");
    }
}
