// This code is part of rfqontrol.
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

val junitVersion = "6.1.3"
/** The first Java with the Foreign Function & Memory API. */
val javaVersion = 22

repositories {
    mavenCentral()
}

dependencies {
    testImplementation("org.junit.jupiter:junit-jupiter:$junitVersion")
    testRuntimeOnly("org.junit.platform:junit-platform-launcher:$junitVersion")
}

java {
    withSourcesJar()
    withJavadocJar()
}

sourceSets.main {
    java.srcDirs("generated/rfqontrol", "generated/rfqontrol_twin")
}

tasks.withType<JavaCompile>().configureEach {
    options.release = javaVersion
    options.compilerArgs.addAll(listOf("-Xlint:all", "-Xdoclint:all,-missing", "-Werror"))
}

// The libraries that scripts/build-libraries.sh built: native/<system>/<file>.
tasks.processResources {
    from("native") {
        into("rfqontrol/native")
    }
}

// Whoever gets a jar gets its licence too, and that of the code it is derived from.
tasks.withType<Jar>().configureEach {
    metaInf {
        from("../../LICENSE", "../../NOTICE")
    }
}

// The generated layer is no part of what a user calls: the docs see its classes, and do not show them.
tasks.javadoc {
    exclude("module-info.java", "rfqontrol/RfqontrolLayer.java", "rfqontrol/RfqontrolTwinLayer.java")
    classpath += sourceSets.main.get().output
    modularity.inferModulePath = false
    (options as StandardJavadocDocletOptions).addBooleanOption("Xdoclint:all,-missing", true)
}

// The emulators of a cluster and of an SPI rack, which the tests start as programs of their own.
val buildEmulator = tasks.register<Exec>("buildEmulator") {
    commandLine("scripts/build-emulator.sh")
}

tasks.test {
    dependsOn(buildEmulator)
    useJUnitPlatform()
    jvmArgs("--enable-native-access=ALL-UNNAMED")
    systemProperty("rfqontrol.version", version)
    // What the tests read, besides the classes: a change to it runs them again.
    inputs.dir("../../crates/twin/twin/examples/data")
    inputs.dir("../../crates/interface/rust/examples/data")
    inputs.dir("../fixtures")
    inputs.dir("examples")
    inputs.files("README.md", "../../docs/src/reference/java.md")
}

publishing {
    publications {
        create<MavenPublication>("package") {
            from(components["java"])
            pom {
                description = "OpenQASM 3 programs compiled for Qblox clusters, and run on them."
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
