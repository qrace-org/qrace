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

/// Projects, which have the time that jobs take, and requests for more of it.
library;

import 'booking.dart';
import 'generated/qrace/api.dart' as layer;
import 'generated/qrace/enums.dart';

/// A group of users with time on the backends of a cloud.
final class Project {
  Project._(layer.Project found)
    : id = found.id ?? '',
      name = found.name ?? '',
      description = found.description ?? '',
      isPersonal = found.isPersonal,
      isActive = found.isActive,
      isPulseAllowed = found.isPulseAllowed,
      qpuSeconds = found.qpuSeconds;

  final String id;
  final String name;
  final String description;

  /// Whether it is the one that a user has to themselves.
  final bool isPersonal;

  /// Whether it may run jobs.
  final bool isActive;

  /// Whether its jobs may have pulses of their own.
  final bool isPulseAllowed;

  /// The seconds left on the backends, which its last job may have made negative.
  final double qpuSeconds;

  @override
  String toString() => 'Project($name)';
}

/// What a user asked a cloud for, and what became of it.
final class Request {
  Request._(layer.Request found)
    : id = found.id ?? '',
      kind = found.kind ?? '',
      projectName = found.projectName ?? '',
      qpuSeconds = found.qpuSeconds,
      reason = found.reason ?? '',
      status = found.status,
      answer = found.answer ?? '',
      grantedQpuSeconds = found.grantedQpuSeconds,
      createdAt = readTime(found.createdAt);

  final String id;

  /// What it asks for, as the cloud names it: `time`, `new-project`, `pulses` or `membership`.
  final String kind;

  /// The name of the project it is about.
  final String projectName;

  /// The seconds that it asks for, or 0 if it is for something else.
  final double qpuSeconds;

  /// Why, as its user said.
  final String reason;

  final RequestStatus status;

  /// What the one who decided had to say, or an empty text.
  final String answer;

  /// The seconds that it was granted, or 0.
  final double grantedQpuSeconds;

  /// When it was made, in UTC.
  final DateTime createdAt;

  @override
  String toString() => 'Request($kind, ${status.name})';
}

/// Copies projects out of the library.
List<Project> readProjects(layer.Projects list) =>
    List.generate(layer.projectsGetCount(list), (index) => Project._(layer.projectsGetProject(list, index)));

/// Copies requests out of the library.
List<Request> readRequests(layer.Requests list) =>
    List.generate(layer.requestsGetCount(list), (index) => Request._(layer.requestsGetRequest(list, index)));
