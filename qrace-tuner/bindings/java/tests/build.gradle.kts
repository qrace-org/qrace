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

// Needs this package and qrace-control's as they are installed: scripts/test.sh makes them, and runs these tests.
plugins {
    java
}

val junitVersion = "6.1.3"
/** The first Java with the Foreign Function & Memory API. */
val javaVersion = 22

repositories {
    mavenCentral {
        // Ours are those that were just packed, also if Maven Central has some of the same version.
        content { excludeGroup("io.github.qrace-org") }
    }
    maven {
        url = uri(providers.gradleProperty("packages").get())
    }
    maven {
        url = uri(providers.gradleProperty("controlPackages").get())
    }
}

dependencies {
    testImplementation("io.github.qrace-org:qrace-tuner:2027.1.0-rc.3")
    testImplementation("io.github.qrace-org:qrace-control:2027.1.0-rc.3")
    testImplementation("org.junit.jupiter:junit-jupiter:$junitVersion")
    testRuntimeOnly("org.junit.platform:junit-platform-launcher:$junitVersion")
}

tasks.withType<JavaCompile>().configureEach {
    options.release = javaVersion
    options.compilerArgs.addAll(listOf("-Xlint:all", "-Xdoclint:all,-missing", "-Werror"))
}

tasks.test {
    useJUnitPlatform()
    jvmArgs("--enable-native-access=ALL-UNNAMED")
    // Only compiled code lets go of a session before its method ends, which one of the tests is about.
    jvmArgs("-Xcomp", "-XX:CompileCommand=quiet", "-XX:CompileCommand=compileonly,qrace.tuner.*::*")
    workingDir = file("../../../crates/tuner/tests/chips/two_transmons")
    testLogging {
        events("passed", "skipped", "failed")
        exceptionFormat = org.gradle.api.tasks.testing.logging.TestExceptionFormat.FULL
    }
    // The library may be another where the jars' names are the same.
    outputs.upToDateWhen { false }
}
