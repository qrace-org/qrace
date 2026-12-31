# This code is part of qrace.
#
# (C) Copyright Chalmers Next Labs AB 2026
#
# This code is licensed under the Apache License, Version 2.0. You may
# obtain a copy of this license in the LICENSE file in the root directory
# of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
#
# Any modifications or derivative works of this code must retain this
# copyright notice, and modified files need to carry a notice indicating
# that they have been altered from the originals.

module Qrace
  # A group of users with time on the backends of a cloud.
  #
  # `is_personal` is whether it is the one that a user has to themselves, `is_active` whether it may run jobs, and
  # `is_pulse_allowed` whether its jobs may have pulses of their own. `qpu_seconds` is the time left on the backends, which
  # its last job may have made negative.
  Project = Data.define(:id, :name, :description, :is_personal, :is_active, :is_pulse_allowed, :qpu_seconds) do
    # Copies projects out of the library, and frees what it has for them.
    def self.read_all(handle) # :nodoc:
      Array.new(QraceLayer.projects_get_count(handle)) do |index|
        new(**QraceLayer.projects_get_project(handle, index).to_h)
      end
    ensure
      handle.close
    end
  end

  # What a user asked a cloud for, and what became of it.
  #
  # `kind` is what it asks for, as the cloud names it: `time`, `new-project`, `pulses` or `membership`. `project_name` is
  # the project it is about, `qpu_seconds` the time that it asks for, or 0, and `reason` why. `status` is one of
  # `:pending`, `:granted`, `:declined` and `:withdrawn`. `answer` is what the one who decided had to say, or empty, and
  # `granted_qpu_seconds` the time that it was granted, or 0. `created_at` is a Time in UTC.
  Request = Data.define(
    :id, :kind, :project_name, :qpu_seconds, :reason, :status, :answer, :granted_qpu_seconds, :created_at
  ) do
    # Copies requests out of the library, and frees what it has for them.
    def self.read_all(handle) # :nodoc:
      Array.new(QraceLayer.requests_get_count(handle)) do |index|
        found = QraceLayer.requests_get_request(handle, index)
        new(**found.to_h, created_at: Times.read(found.created_at))
      end
    ensure
      handle.close
    end
  end
end
