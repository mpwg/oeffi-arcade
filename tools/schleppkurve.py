# SPDX-License-Identifier: AGPL-3.0-or-later
"""Schleppkurve eines 18-m-Gelenkbusses entlang der Vorderachslinie."""

from math import hypot

import numpy as np
from shapely import get_coordinates


def bus_envelope(track):
    def unit(v):
        return v / hypot(*v)

    def corners(a, direction, front, rear):
        dx, dz = direction
        edge = np.array([-dz, dx]) * 1.275
        return [
            a + l * direction + s * edge
            for l, s in [(front, -1), (front, 1), (-rear, 1), (-rear, -1)]
        ]

    axle = np.array(track.coords[0])
    cab = trailer = unit(np.array(track.coords[1]) - axle)
    link = axle - 7.4 * cab
    frames = []
    ds = np.arange(0, track.length, 0.2)
    for position in get_coordinates(track.interpolate(ds)):
        cab = unit(5.9 * cab + (position - axle))
        axle = position
        new_link = axle - 7.4 * cab
        trailer = unit(4.5 * trailer + (new_link - link))
        link = new_link
        frames.append(corners(axle, cab, 2.7, 7.4) + corners(link, trailer, 0, 7.9))
    return np.array(frames), ds
