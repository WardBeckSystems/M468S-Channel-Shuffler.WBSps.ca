# MIDI 2.0 profile: Channel-Shuffler.WBSps.ca

Draft, under the development manufacturer identifier 7D. Written by `tools/midi2_profiles.py`; do not edit by hand.

## Profile messages (universal System Exclusive sub-ID 2)

| Sub-ID | Message |
|---|---|
| `20` | Profile Inquiry |
| `21` | Reply to Profile Inquiry |
| `22` | Set Profile On |
| `23` | Set Profile Off |
| `24` | Profile Enabled Report |
| `25` | Profile Disabled Report |

## racks (bucket CONTROL, 19)

Profile `7D 00 00 13 01`. Resources: ResourceList, DeviceInfo, State, X-Blocks.

Blocks and connections: [BLOCKS.md](../BLOCKS.md).

| Parameter | Kind |
|---|---|
| `racks/m468s/ch` | number |
| `racks/m468s/insert` | bool |
| `racks/m468s/law_db` | number |
| `racks/m468s/on` | bool |
| `racks/m468s/out_db` | number |
| `racks/m468s/out_drive` | number |
| `racks/m468s/pre_drive` | number |
| `racks/m468s/pre_gain_db` | number |
| `racks/m468s/preset` | number |

A further copy of a rack module is `racks/<module>-<number>/...`, with the same parameters.
