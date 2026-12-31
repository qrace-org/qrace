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

/** Projects, which have the time that jobs take, and requests for more of it. */

import type {
  QraceProjects,
  QraceRequests,
  QraceRequestStatus,
} from '../generated/qrace/index.js';
import { readTime } from './booking.js';
import { native } from './native.js';

/** The status of each number the C ABI has for one. */
const REQUEST_STATUSES: Record<QraceRequestStatus, RequestStatus> = {
  0: 'pending',
  1: 'granted',
  2: 'declined',
  3: 'withdrawn',
};

/** A group of users with time on the backends of a cloud. */
export interface Project {
  id: string;
  name: string;
  description: string;
  /** Whether it is the one that a user has to themselves. */
  isPersonal: boolean;
  /** Whether it may run jobs. */
  isActive: boolean;
  /** Whether its jobs may have pulses of their own. */
  isPulseAllowed: boolean;
  /** The seconds left on the backends, which its last job may have made negative. */
  qpuSeconds: number;
}

/** Where a request is. A pending one awaits a decision, and the one who asked withdrew their own. */
export type RequestStatus = 'pending' | 'granted' | 'declined' | 'withdrawn';

/** What a user asked a cloud for, and what became of it. */
export interface Request {
  id: string;
  /** What it asks for, as the cloud names it: `time`, `new-project`, `pulses` or `membership`. */
  kind: string;
  /** The name of the project it is about. */
  projectName: string;
  /** The seconds that it asks for, or 0 if it is for something else. */
  qpuSeconds: number;
  /** Why, as its user said. */
  reason: string;
  status: RequestStatus;
  /** What the one who decided had to say, or an empty text. */
  answer: string;
  /** The seconds that it was granted, or 0. */
  grantedQpuSeconds: number;
  createdAt: Date;
}

/**
 * Copies projects out of the library.
 *
 * @internal
 */
export function readProjects(list: QraceProjects): Project[] {
  return Array.from({ length: native.projectsGetCount(list) }, (_, index) => {
    const found = native.projectsGetProject(list, index);
    return {
      ...found,
      id: found.id ?? '',
      name: found.name ?? '',
      description: found.description ?? '',
    };
  });
}

/**
 * Copies requests out of the library.
 *
 * @internal
 */
export function readRequests(list: QraceRequests): Request[] {
  return Array.from({ length: native.requestsGetCount(list) }, (_, index) => {
    const found = native.requestsGetRequest(list, index);
    return {
      id: found.id ?? '',
      kind: found.kind ?? '',
      projectName: found.projectName ?? '',
      qpuSeconds: found.qpuSeconds,
      reason: found.reason ?? '',
      status: REQUEST_STATUSES[found.status],
      answer: found.answer ?? '',
      grantedQpuSeconds: found.grantedQpuSeconds,
      createdAt: readTime(found.createdAt),
    };
  });
}
