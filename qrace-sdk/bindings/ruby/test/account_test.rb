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

require_relative 'utils/circuits'
require_relative 'utils/stand_in'

class AccountTest < Minitest::Test
  # When someone else has booked the backend, for an hour.
  NINE = Time.utc(2100, 1, 1, 9)
  HOUR = 3600

  def setup
    @provider = Qrace::Provider.new(StandIn.url, token: StandIn::TOKEN)
    @backend = @provider.get_backend('sim_3q')
  end

  def test_a_backend_is_booked_and_the_booking_moved_and_cancelled
    id = @backend.create_booking(NINE + HOUR, NINE + (2 * HOUR))
    @backend.change_booking(id, NINE + (3 * HOUR), NINE + (4 * HOUR))
    mine = @backend.my_bookings
    all = @backend.bookings
    @backend.cancel_booking(id)

    moved = Qrace::Booking.new(id:, user_id: 'ada', starts_at: NINE + (3 * HOUR), ends_at: NINE + (4 * HOUR))
    assert_equal [moved], mine
    assert_equal ['', NINE], [all.first.user_id, all.first.starts_at]
    assert_empty @backend.my_bookings
    taken = assert_raises(Qrace::Error) { @backend.create_booking(NINE, NINE + HOUR) }
    assert_includes taken.message, 'another booking is in the way'
    assert_raises(TypeError) { @backend.create_booking('9:00', '10:00') }
  end

  def test_the_rules_for_bookings_are_read
    expected = Qrace::BookingRules.new(
      min_length: 60.0, max_length: 7200.0, max_per_day: 4, max_idle_time: 300.0, max_days_ahead: 14
    )

    assert_equal expected, @backend.booking_rules
  end

  def test_the_projects_of_a_user_are_listed_with_the_time_left
    personal, shared = @provider.projects

    assert personal.is_personal
    assert_equal ['project-2', 'Qubit physics', 'Coherence of new chips'], [shared.id, shared.name, shared.description]
    assert_equal [false, false, true], [shared.is_personal, shared.is_active, shared.is_pulse_allowed]
    assert_in_delta(-1.5, shared.qpu_seconds)
  end

  def test_time_is_asked_for_and_the_answer_read
    id = @provider.create_time_request('project-2', 7200, 'One more sweep')

    pending, granted = @provider.requests
    expected = Qrace::Request.new(
      id: 'granted-request', kind: 'time', project_name: 'Qubit physics', qpu_seconds: 3600.0,
      reason: 'A sweep of all couplers', status: :granted, answer: 'Half of it for now',
      granted_qpu_seconds: 1800.0, created_at: Time.utc(2026, 12, 28, 10)
    )
    assert_equal [id, 'One more sweep', :pending], [pending.id, pending.reason, pending.status]
    assert_equal expected, granted
  end

  def test_a_job_takes_the_time_of_the_project_it_names
    circuit = Circuits.make_bell_pair

    assert_equal :done, @backend.run(circuit, project_id: 'project-1').wait
    refused = assert_raises(Qrace::Error) { @backend.run(circuit, project_id: 'project-3') }
    assert_includes refused.message, 'there is no such project'
  end
end
