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

using Alqontrol.Generated;

namespace Alqontrol;

/// <summary>
/// A server that knows some quantum computers. A call that asks it waits for the answer: a program that has
/// other work to do meanwhile gives it to <see cref="Task.Run(Action)"/>.
/// </summary>
public sealed class Provider : IDisposable
{
    private readonly AlqProvider handle;

    /// <summary>Makes a provider of the server at an address. Nothing is sent yet.</summary>
    /// <param name="url">Where the server is, on the internet, on a network or on this computer.</param>
    /// <param name="token">The app token of an account on it. A server without accounts needs none.</param>
    public Provider(string url, string? token = null)
    {
        var checkedUrl = Arguments.CheckText(url, nameof(url));
        var checkedToken = token is null ? null : Arguments.CheckText(token, nameof(token));
        handle = AlqApi.ProviderNew(checkedUrl, checkedToken);
    }

    private Provider(AlqProvider handle)
    {
        this.handle = handle;
    }

    /// <summary>
    /// Makes a provider of a backend itself, with no frontend in between. Nothing is sent yet.
    /// </summary>
    /// <param name="url">Where the backend is.</param>
    /// <param name="client">The name that its admin registered this program's public key under.</param>
    /// <param name="keyFile">
    /// The PEM file of its private key, which signs each request and is never sent.
    /// </param>
    public static Provider WithKey(string url, string client, string keyFile)
    {
        var checkedUrl = Arguments.CheckText(url, nameof(url));
        var checkedClient = Arguments.CheckText(client, nameof(client));
        var checkedFile = Arguments.CheckText(keyFile, nameof(keyFile));
        return new Provider(AlqApi.ProviderNewWithKey(checkedUrl, checkedClient, checkedFile));
    }

    private AlqProvider Handle
    {
        get
        {
            ObjectDisposedException.ThrowIf(handle.IsClosed, this);
            return handle;
        }
    }

    /// <summary>
    /// Gives the same backend for one of the client's own users, whose jobs no other user sees.
    /// </summary>
    public Provider ForUser(string user)
    {
        return new Provider(AlqApi.ProviderGetForUser(Handle, Arguments.CheckText(user, nameof(user))));
    }

    /// <summary>Asks the server for the quantum computers it knows, those that are offline too.</summary>
    public IReadOnlyList<Backend> Backends()
    {
        using var list = AlqApi.ProviderGetBackends(Handle);
        var backends = new List<Backend>();
        var count = AlqApi.BackendsGetCount(list);
        for (nuint index = 0; index < count; index++)
        {
            backends.Add(new Backend(AlqApi.BackendsGetBackend(list, index)));
        }
        return backends;
    }

    /// <summary>Asks the server for the quantum computer of a name.</summary>
    public Backend GetBackend(string name)
    {
        return new Backend(AlqApi.ProviderGetBackend(Handle, Arguments.CheckText(name, nameof(name))));
    }

    /// <summary>Asks the server for a job that was sent before, from this program or another.</summary>
    public Job Job(string jobId)
    {
        return new Job(AlqApi.ProviderGetJob(Handle, Arguments.CheckText(jobId, nameof(jobId))));
    }

    /// <summary>Gives the memory of the provider back now.</summary>
    public void Dispose()
    {
        handle.Dispose();
    }
}
