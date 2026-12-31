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

using Qrace.Generated;

namespace Qrace;

/// <summary>
/// A server that knows some quantum computers. A call that asks it waits for the answer: a program that has
/// other work to do meanwhile gives it to <see cref="Task.Run(Action)"/>.
/// </summary>
public sealed class Provider : IDisposable
{
    private readonly QraceProvider handle;

    /// <summary>Makes a provider of the cloud at an address. Nothing is sent yet.</summary>
    /// <param name="url">Where the cloud is, on the internet, on a network or on this computer.</param>
    /// <param name="token">One that its page Tokens gave.</param>
    public Provider(string url, string token)
    {
        var checkedUrl = Arguments.CheckText(url, nameof(url));
        var checkedToken = Arguments.CheckText(token, nameof(token));
        handle = QraceApi.ProviderNew(checkedUrl, checkedToken);
    }

    private Provider(QraceProvider handle)
    {
        this.handle = handle;
    }

    /// <summary>
    /// Makes a provider of a runner itself, with no cloud in between. Nothing is sent yet.
    /// </summary>
    /// <param name="url">Where the runner is.</param>
    /// <param name="client">The name that its admin registered this program's public key under.</param>
    /// <param name="keyFile">
    /// The PEM file of its private key, which signs each request and is never sent.
    /// </param>
    public static Provider WithKey(string url, string client, string keyFile)
    {
        var checkedUrl = Arguments.CheckText(url, nameof(url));
        var checkedClient = Arguments.CheckText(client, nameof(client));
        var checkedFile = Arguments.CheckText(keyFile, nameof(keyFile));
        return new Provider(QraceApi.ProviderNewWithKey(checkedUrl, checkedClient, checkedFile));
    }

    private QraceProvider Handle
    {
        get
        {
            ObjectDisposedException.ThrowIf(handle.IsClosed, this);
            return handle;
        }
    }

    /// <summary>
    /// Gives the same runner for one of the client's own users, whose jobs no other user sees.
    /// </summary>
    public Provider ForUser(string user)
    {
        return new Provider(QraceApi.ProviderGetForUser(Handle, Arguments.CheckText(user, nameof(user))));
    }

    /// <summary>Asks the server for the quantum computers it knows, those that are offline too.</summary>
    public IReadOnlyList<Backend> Backends()
    {
        using var list = QraceApi.ProviderGetBackends(Handle);
        var backends = new List<Backend>();
        var count = QraceApi.BackendsGetCount(list);
        for (nuint index = 0; index < count; index++)
        {
            backends.Add(new Backend(QraceApi.BackendsGetBackend(list, index)));
        }
        return backends;
    }

    /// <summary>Asks the server for the quantum computer of a name.</summary>
    public Backend GetBackend(string name)
    {
        return new Backend(QraceApi.ProviderGetBackend(Handle, Arguments.CheckText(name, nameof(name))));
    }

    /// <summary>Asks the server for a job that was sent before, from this program or another.</summary>
    public Job Job(string jobId)
    {
        return new Job(QraceApi.ProviderGetJob(Handle, Arguments.CheckText(jobId, nameof(jobId))));
    }

    /// <summary>
    /// Asks the cloud for the projects of the token's user, by name. The token must be for no project.
    /// </summary>
    public IReadOnlyList<Project> Projects()
    {
        return Project.ReadAll(QraceApi.ProviderGetProjects(Handle));
    }

    /// <summary>
    /// Asks the cloud for what the token's user asked for, the newest first, with the answers. The token must be
    /// for no project.
    /// </summary>
    public IReadOnlyList<Request> Requests()
    {
        return Request.ReadAll(QraceApi.ProviderGetRequests(Handle));
    }

    /// <summary>
    /// Asks the administrators of the cloud for more time for a project, and gives the id of the request. Their
    /// answer is in <see cref="Requests"/>, once they have decided. The token must be for no project.
    /// </summary>
    /// <param name="projectId">The id of one of the <see cref="Projects"/>.</param>
    /// <param name="qpuSeconds">How many seconds more.</param>
    /// <param name="reason">Why, for the administrators to read.</param>
    public string CreateTimeRequest(string projectId, double qpuSeconds, string reason)
    {
        var checkedId = Arguments.CheckText(projectId, nameof(projectId));
        var checkedReason = Arguments.CheckText(reason, nameof(reason));
        return QraceApi.ProviderCreateTimeRequest(Handle, checkedId, qpuSeconds, checkedReason) ?? "";
    }

    /// <summary>Gives the memory of the provider back now.</summary>
    public void Dispose()
    {
        handle.Dispose();
    }
}
