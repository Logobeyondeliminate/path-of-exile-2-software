"""Named sample presets. Values are examples for the write-up."""

PRESETS = {
    'Map Radar': 'Path of Exile 2 entry called Map Radar.',
    'Loot Filter': 'Path of Exile 2 entry called Loot Filter.',
    'Price Tracker': 'Price Tracker for Path of Exile 2.',
}


def names():
    return list(PRESETS)


def get(name):
    return PRESETS[name]
# m2pj-ad02
