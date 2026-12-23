# This code is part of Tergite
#
# (C) Copyright Chalmers Next Labs AB 2026
#
# This code is licensed under the Apache License, Version 2.0. You may
# obtain a copy of this license in the LICENSE.txt file in the root directory
# of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
#
# Any modifications or derivative works of this code must retain this
# copyright notice, and modified files need to carry a notice indicating
# that they have been altered from the originals.
"""Describes everything an HDF5 file holds that a reader can see: each object's links, in
their order, its attributes, types, shapes, values and creation properties"""

import json
import sys

import h5py


def get_type(tid):
    cls = tid.get_class()
    found = {"class": cls, "size": tid.get_size()}
    if cls == h5py.h5t.COMPOUND:
        found["members"] = [
            [
                tid.get_member_name(i).decode(),
                tid.get_member_offset(i),
                get_type(tid.get_member_type(i)),
            ]
            for i in range(tid.get_nmembers())
        ]
    elif cls == h5py.h5t.ENUM:
        found["base"] = get_type(tid.get_super())
        found["members"] = [
            [tid.get_member_name(i).decode(), int(tid.get_member_value(i))]
            for i in range(tid.get_nmembers())
        ]
    elif cls == h5py.h5t.STRING:
        found.update(
            variable=tid.is_variable_str(),
            cset=tid.get_cset(),
            strpad=tid.get_strpad(),
        )
    elif cls == h5py.h5t.INTEGER:
        found.update(
            order=tid.get_order(), sign=tid.get_sign(), precision=tid.get_precision()
        )
    elif cls == h5py.h5t.FLOAT:
        found.update(order=tid.get_order(), precision=tid.get_precision())
    return found


def get_value(value):
    if hasattr(value, "tolist"):
        value = value.tolist()
    if isinstance(value, list):
        return [get_value(item) for item in value]
    if isinstance(value, complex):
        return [repr(value.real), repr(value.imag)]
    if isinstance(value, bytes):
        return value.decode()
    if isinstance(value, float):
        return repr(value)
    return value


def get_attributes(obj):
    names = []
    for index in range(len(obj.attrs)):
        attribute = h5py.h5a.open(obj.id, index=index)
        names.append(attribute.name.decode())
    found = []
    for name in sorted(names):
        attribute = h5py.h5a.open(obj.id, name.encode())
        found.append(
            {
                "name": name,
                "type": get_type(attribute.get_type()),
                "shape": list(attribute.shape),
                "value": get_value(obj.attrs[name]),
            }
        )
    return found


def get_object(obj, path):
    found = {"path": path, "attributes": get_attributes(obj)}
    if isinstance(obj, h5py.Group):
        plist = obj.id.get_create_plist()
        found["kind"] = "group"
        found["track_times"] = plist.get_obj_track_times()
        found["link_order"] = plist.get_link_creation_order()
        found["attribute_order"] = plist.get_attr_creation_order()
        # h5py iterates a group that tracks its order by it, and by name otherwise
        found["children"] = [
            get_object(obj[name], f"{path}/{name}") for name in obj.keys()
        ]
        found["link_csets"] = [
            obj.id.links.get_info(name.encode()).cset for name in obj.keys()
        ]
    else:
        plist = obj.id.get_create_plist()
        found.update(
            kind="dataset",
            type=get_type(obj.id.get_type()),
            shape=list(obj.shape),
            maxshape=list(obj.maxshape),
            layout=plist.get_layout(),
            filters=plist.get_nfilters(),
            fill_time=plist.get_fill_time(),
            alloc_time=plist.get_alloc_time(),
            track_times=plist.get_obj_track_times(),
            attribute_order=plist.get_attr_creation_order(),
            value=get_value(obj[()]),
        )
    return found


def describe(path):
    with h5py.File(path, "r") as file:
        found = get_object(file, "")
        found["superblock"] = file.id.get_create_plist().get_version()[0]
    return found


if __name__ == "__main__":
    print(json.dumps([describe(path) for path in sys.argv[1:]], indent=1))
