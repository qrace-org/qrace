// This code is part of qrace.
//
// (C) Copyright Chalmers Next Labs AB 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

plugins {
    `java-library`
    `maven-publish`
}

group = "io.github.qrace-org"
version = "2027.1.0-rc.4"

val jacksonVersion = "2.18.6"
val junitVersion = "6.1.3"
/** The first Java with the Foreign Function & Memory API. */
val javaVersion = 22

repositories {
    mavenCentral()
}

dependencies {
    testImplementation("com.fasterxml.jackson.core:jackson-databind:$jacksonVersion")
    testImplementation("org.junit.jupiter:junit-jupiter:$junitVersion")
    testRuntimeOnly("org.junit.platform:junit-platform-launcher:$junitVersion")
}

java {
    withSourcesJar()
    withJavadocJar()
}

sourceSets.main {
    java.srcDir("generated/qrace")
}

tasks.withType<JavaCompile>().configureEach {
    options.release = javaVersion
    options.compilerArgs.addAll(listOf("-Xlint:all", "-Xdoclint:all,-missing", "-Werror"))
}

// The libraries that scripts/build-library.sh built: native/<system>/<file>.
tasks.processResources {
    from("native") {
        into("qrace/native")
    }
}

// Whoever gets a jar gets its licence too, and the notices of the code in it.
tasks.withType<Jar>().configureEach {
    metaInf {
        from("../../LICENSE", "../../NOTICE")
    }
}

// The generated layer is no part of what a user calls: the docs see its classes, and do not show them.
tasks.javadoc {
    exclude("module-info.java", "qrace/generated/**")
    classpath += sourceSets.main.get().output
    modularity.inferModulePath = false
    (options as StandardJavadocDocletOptions).addBooleanOption("Xdoclint:all,-missing", true)
}

tasks.test {
    useJUnitPlatform()
    jvmArgs("--enable-native-access=ALL-UNNAMED")
    systemProperty("qrace.version", version)
    // What the tests read, besides the classes: a change to it runs them again.
    inputs.dir("../cases")
    inputs.files("README.md", "../../docs/src/getting-started.md", "../../docs/src/reference/java.md")
}

publishing {
    publications {
        create<MavenPublication>("package") {
            from(components["java"])
            pom {
                name = "qrace"
                url = "https://qrace-org.github.io/qrace"
                description = "Quantum circuits as OpenQASM 3 programs: built, drawn, simulated and run on backends."
                licenses {
                    license {
                        name = "Apache-2.0"
                        url = "https://www.apache.org/licenses/LICENSE-2.0"
                    }
                }
                developers {
                    developer {
                        name = "Chalmers Next Labs AB"
                        organization = "Chalmers Next Labs AB"
                        email = "contact@quantum.chalmersnextlabs.se"
                    }
                }
                scm {
                    url = "https://github.com/qrace-org/qrace"
                    connection = "scm:git:https://github.com/qrace-org/qrace.git"
                    developerConnection = "scm:git:ssh://git@github.com/qrace-org/qrace.git"
                }
            }
        }
    }
    // A folder, which a project takes the package from until it is published.
    repositories {
        maven {
            name = "folder"
            url = uri("packages")
        }
    }
}
