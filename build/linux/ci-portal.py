"""Serve just the XDG file chooser on the disposable Xvfb session bus."""
import os
from pathlib import Path
import sys

import dbus
from dbus.mainloop.glib import DBusGMainLoop
import dbus.service
from gi.repository import GLib

assert os.environ.get("GITHUB_ACTIONS") == "true"
assert os.environ.get("RUNNER_ENVIRONMENT") == "github-hosted"
assert os.environ.get("XDG_SESSION_TYPE") == "x11" and os.geteuid() != 0

DBusGMainLoop(set_as_default=True)
bus = dbus.SessionBus()
name = dbus.service.BusName("org.freedesktop.portal.Desktop", bus, do_not_queue=True)
chooser = "org.freedesktop.portal.FileChooser"
target = Path(sys.argv[1])
assert target.is_absolute() and target.is_file()
requests = []


class Request(dbus.service.Object):
    @dbus.service.signal("org.freedesktop.portal.Request", signature="ua{sv}")
    def Response(self, status, results):
        pass


class Portal(dbus.service.Object):
    @dbus.service.method("org.freedesktop.DBus.Properties", in_signature="ss", out_signature="v")
    def Get(self, interface, key):
        if interface == chooser and key == "version":
            return dbus.UInt32(4)
        raise dbus.exceptions.DBusException("Unknown property")

    @dbus.service.method("org.freedesktop.DBus.Properties", in_signature="s", out_signature="a{sv}")
    def GetAll(self, interface):
        return {"version": dbus.UInt32(4)} if interface == chooser else {}

    @dbus.service.method(chooser, in_signature="ssa{sv}", out_signature="o", sender_keyword="sender")
    def OpenFile(self, parent, title, options, sender=None):
        assert not options.get("multiple") and not options.get("directory")
        owner = sender.lstrip(":").replace(".", "_")
        path = f"/org/freedesktop/portal/desktop/request/{owner}/{options['handle_token']}"
        request = Request(bus, path)
        requests.append(request)

        def reply():
            request.Response(0, {"uris": dbus.Array([target.as_uri()], signature="s")})
            print("XDG chooser returned a file URI", flush=True)
            return False

        GLib.timeout_add(150, reply)
        return dbus.ObjectPath(path)


portal = Portal(bus, "/org/freedesktop/portal/desktop")
Path(sys.argv[2]).touch()
GLib.MainLoop().run()
