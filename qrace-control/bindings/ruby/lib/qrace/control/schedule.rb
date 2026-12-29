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

module Qrace::Control
  # A schedule of gates and pulse-level operations: what a ScheduleBuilder builds, or what is read from its JSON.
  class Schedule < Document
    def self.read(text, format) = QraceControlLayer.schedule_read(text, format)
    private_class_method :read

    # A copy that is run `repetitions` times, at least once.
    def with_repetitions(repetitions)
      Schedule.new(QraceControlLayer.schedule_with_repetitions(handle, repetitions))
    end

    # Gives the schedule as the text of JSON.
    def to_json(*) = QraceControlLayer.schedule_to_json(handle)
  end

  # A schedule compiled for a device: its pulses and acquisitions, each at its time.
  class TimedSchedule < Document
    def self.read(text, format) = QraceControlLayer.timed_schedule_read(text, format)
    private_class_method :read

    # Gives the schedule as the text of JSON.
    def to_json(*) = QraceControlLayer.timed_schedule_to_json(handle)
  end

  # One more place an operation may go: `rel_time` seconds from the point `ref_pt` of the operation labelled
  # `ref_schedulable`, or from the start of the schedule, to its own point `ref_pt_new`. A point is `:start`,
  # `:center` or `:end`. The operation starts at the latest of its places.
  TimingConstraint = Data.define(:rel_time, :ref_schedulable, :ref_pt, :ref_pt_new) do
    def initialize(rel_time: 0, ref_schedulable: nil, ref_pt: nil, ref_pt_new: nil) = super
  end

  # Places the operations of Operations, each against another, and builds a Schedule of them.
  #
  # `clocks` are frequencies by the name of a clock, in place of those of the device configuration. A schedule with a
  # `duration`, in seconds, lasts that long.
  class ScheduleBuilder
    def initialize(name: '', repetitions: 1, clocks: {}, duration: nil)
      @handle = QraceControlLayer.schedule_builder_new(name, repetitions)
      clocks.each { |clock, frequency| QraceControlLayer.schedule_builder_set_clock(@handle, clock.to_s, frequency) }
      QraceControlLayer.schedule_builder_set_duration(@handle, duration) if duration
    end

    # Adds an operation, or a Schedule that is done as one, `rel_time` seconds after the operation labelled `ref_op`,
    # or after the one added before it. `ref_pt` is the point of that one, its end if left out, and `ref_pt_new` the
    # point of this one, its start if left out. Returns the builder.
    def add(operation, label: nil, rel_time: 0, ref_op: nil, ref_pt: nil, ref_pt_new: nil, timing_constraints: [])
      placement = QraceControlLayer::Placement.new(
        label: label, rel_time: rel_time, ref_op: ref_op,
        ref_pt: get_point(ref_pt), ref_pt_new: get_point(ref_pt_new)
      )
      constraints = timing_constraints.map { |constraint| make_constraint(constraint) }
      QraceControlLayer.schedule_builder_add(@handle, Operations.make_operation(operation), placement, constraints)
      self
    end

    # Gives the Schedule of the operations added so far, checked.
    def build = Schedule.new(QraceControlLayer.schedule_builder_build(@handle))

    private

    def make_constraint(constraint)
      QraceControlLayer::TimingConstraint.new(
        rel_time: constraint.rel_time, ref_schedulable: constraint.ref_schedulable,
        ref_pt: get_point(constraint.ref_pt), ref_pt_new: get_point(constraint.ref_pt_new)
      )
    end

    # 0 is the default point.
    def get_point(point)
      point ? QraceControlLayer.get_number(QraceControlLayer::REFERENCE_POINT, point, 'ref_pt') : 0
    end
  end

  # Compiles a schedule of gates into a TimedSchedule for a device.
  def self.compile_to_device(schedule, device)
    TimedSchedule.new(QraceControlLayer.compile_to_device(schedule.handle, device.handle))
  end
end
