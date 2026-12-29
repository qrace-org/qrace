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

using System.Text;
using Qrace.Control.Tests.Utils;

namespace Qrace.Control.Tests;

public class PackageTests
{
    [Fact]
    public void No_type_of_the_generated_layers_is_public()
    {
        var generatedTypes = typeof(Cluster).Assembly.GetExportedTypes()
            .Where(type => type.Namespace is not null && type.Namespace.EndsWith(".Generated", StringComparison.Ordinal));

        Assert.Empty(generatedTypes);
    }

    [Fact]
    public void Nothing_in_the_package_says_in_which_folders_it_was_built()
    {
        var home = Environment.GetFolderPath(Environment.SpecialFolder.UserProfile);
        var cargoHome = Environment.GetEnvironmentVariable("CARGO_HOME") ?? Path.Combine(home, ".cargo");
        var libraries = Directory.GetFiles(
            Repository.GetPath("bindings/csharp/runtimes"), "*qrace-control*", SearchOption.AllDirectories);

        foreach (var file in libraries.Append(typeof(Cluster).Assembly.Location))
        {
            var content = File.ReadAllBytes(file);
            foreach (var folder in new[] { Repository.GetPath(""), $"{home}/", $"{cargoHome}/" })
            {
                var isInside = content.AsSpan().IndexOf(Encoding.UTF8.GetBytes(folder)) >= 0;
                Assert.False(isInside, $"{file} has {folder} in it");
            }
        }
    }
}
