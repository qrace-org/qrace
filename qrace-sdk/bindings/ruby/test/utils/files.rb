# This code is part of alqontrol.
#
# (C) Copyright Chalmers Next Labs 2026
#
# This code is licensed under the Apache License, Version 2.0. You may
# obtain a copy of this license in the LICENSE file in the root directory
# of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
#
# Any modifications or derivative works of this code must retain this
# copyright notice, and modified files need to carry a notice indicating
# that they have been altered from the originals.

# Finds the files of the repository that tests read.
module Files
  ROOT = File.expand_path('../../../..', __dir__)

  # Gives the path of a file, by its place in the repository.
  def self.get_path(place) = File.join(ROOT, place)

  # Reads the text of a file, by its place in the repository.
  def self.read(place) = File.read(get_path(place), encoding: 'UTF-8')
end
