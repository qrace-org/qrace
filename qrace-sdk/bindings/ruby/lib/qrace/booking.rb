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
  # A time in which a backend runs the jobs of one user, from `starts_at` to `ends_at`, each a Time in UTC. `user_id` is
  # whose it is, or empty: only they and administrators are told.
  Booking = Data.define(:id, :user_id, :starts_at, :ends_at) do
    # Copies bookings out of the library, and frees what it has for them.
    def self.read_all(handle) # :nodoc:
      Array.new(QraceLayer.bookings_get_count(handle)) do |index|
        found = QraceLayer.bookings_get_booking(handle, index)
        new(
          id: found.id,
          user_id: found.user_id,
          starts_at: Times.read(found.starts_at),
          ends_at: Times.read(found.ends_at)
        )
      end
    ensure
      handle.close
    end
  end

  # What a backend allows in a booking. `min_length`, `max_length` and `max_idle_time` are in seconds.
  #
  # `max_per_day` is how many bookings of one user may start on a day, in UTC, and `max_days_ahead` how far ahead one may
  # start. After `max_idle_time` without a job of the user, the backend runs jobs of others meanwhile.
  BookingRules = Data.define(:min_length, :max_length, :max_per_day, :max_idle_time, :max_days_ahead)

  # Times as the library has them: the seconds since 1970.
  module Times # :nodoc:
    def self.read(seconds) = Time.at(seconds).utc.round(6)

    def self.get_seconds(time, name)
      raise TypeError, "`#{name}` must be a Time, not #{time.class}" unless time.is_a?(Time)

      time.to_f
    end
  end
  private_constant :Times
end
