// This code is part of alqontrol.
//
// (C) Copyright Chalmers Next Labs 2026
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

// A placeholder: the name of the package is not chosen yet.
group = "placeholder"
version = "2026.12.0"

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
    java.srcDir("generated/alqontrol")
}

tasks.withType<JavaCompile>().configureEach {
    options.release = javaVersion
    options.compilerArgs.addAll(listOf("-Xlint:all", "-Xdoclint:all,-missing", "-Werror"))
}

// The libraries that scripts/build-library.sh built: native/<system>/<file>.
tasks.processResources {
    from("native") {
        into("alqontrol/native")
    }
}

// Whoever gets a jar gets its licence too.
tasks.withType<Jar>().configureEach {
    metaInf {
        from("../../LICENSE")
    }
}

// The generated layer is no part of what a user calls: the docs see its classes, and do not show them.
tasks.javadoc {
    exclude("module-info.java", "alqontrol/generated/**")
    classpath += sourceSets.main.get().output
    modularity.inferModulePath = false
    (options as StandardJavadocDocletOptions).addBooleanOption("Xdoclint:all,-missing", true)
}

tasks.test {
    useJUnitPlatform()
    jvmArgs("--enable-native-access=ALL-UNNAMED")
    systemProperty("alqontrol.version", version)
    // What the tests read, besides the classes: a change to it runs them again.
    inputs.dir("../cases")
    inputs.files("README.md", "../../docs/src/getting-started.md", "../../docs/src/reference/java.md")
}

publishing {
    publications {
        create<MavenPublication>("package") {
            from(components["java"])
            pom {
                description = "Quantum circuits as OpenQASM 3 programs: built, drawn, simulated and run on backends."
                licenses {
                    license {
                        name = "Apache-2.0"
                        url = "https://www.apache.org/licenses/LICENSE-2.0"
                    }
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
