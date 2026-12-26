#!/bin/sh
# whoever is logged in may use this one device; nothing else is announced again
udevadm control --reload || true
for d in /sys/class/hidraw/*; do
    if grep -qsi -e :00001189:00008890 "$d/device/uevent"; then udevadm trigger --action=add "$d" || true; fi
done
exit 0
