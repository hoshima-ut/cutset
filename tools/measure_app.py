"""Start the desktop app for a measurement and talk to it over the control channel.

docs/reference/filmcraft/control-protocol.md: one JSON request per line with the session token,
one JSON reply per line. The token is made fresh for each launch and passed only through the
child's environment.
"""

import json
import os
from pathlib import Path
import secrets
import socket
import subprocess
import time

PORTS = range(9900, 9910)
NO_PASS = "no UI pass ran"


class ControlError(RuntimeError):
    pass


class Client:
    def __init__(self, port, token, timeout=90.0):
        self.port, self.token, self.timeout = port, token, timeout
        self.sock = self.reader = None
        self.next_id = 0
        self.stalls = 0
        self.wake_path = None

    def connect(self):
        self.close()
        self.sock = socket.create_connection(("127.0.0.1", self.port), timeout=self.timeout)
        self.reader = self.sock.makefile("r", encoding="utf-8")

    def close(self):
        for part in (self.reader, self.sock):
            if part is not None:
                part.close()
        self.sock = self.reader = None

    def call(self, method, params=None, retries=5):
        """One request; a reply that no UI pass ran in time (the window was not drawing) is
        retried, and the retries are counted in `stalls`."""
        for attempt in range(retries + 1):
            try:
                return self.request(method, params)
            except ControlError as error:
                if NO_PASS not in str(error) or attempt == retries:
                    raise
                self.stalls += 1
                self.wake()
        raise ControlError(f"{method}: no reply")

    def wake(self):
        """A window macOS stopped drawing (covered by another window) runs no UI pass; a
        screenshot brings it forward without taking the keyboard (control-protocol.md, Focus)."""
        if self.wake_path is None:
            return
        try:
            self.request("ui.screenshot", {"path": str(self.wake_path)})
        except (ControlError, OSError):
            pass

    def request(self, method, params=None):
        if self.sock is None:
            self.connect()
        self.next_id += 1
        line = json.dumps({"id": self.next_id, "token": self.token, "method": method,
                           "params": params or {}}) + "\n"
        try:
            self.sock.sendall(line.encode("utf-8"))
            reply = self.reader.readline()
        except OSError:
            self.close()
            raise
        if not reply:
            self.close()
            raise ControlError(f"{method}: the connection closed")
        answer = json.loads(reply)
        if not answer.get("ok"):
            raise ControlError(f"{method}: {answer.get('error')}")
        return answer.get("result")

    def execute(self, command, params=None):
        return self.call("engine.execute", {"command": command, "params": params or {}})


class App:
    """One app process with its own data folder; stopped by its PID only."""

    def __init__(self, binary, data_dir, port, args=(), log=None):
        self.binary, self.data_dir, self.port = Path(binary), Path(data_dir), port
        self.args, self.log = list(args), log
        self.token = secrets.token_hex(32)
        self.process = None
        self.client = Client(port, self.token)
        self.client.wake_path = self.data_dir / "wake.png"
        self.started = None

    def start(self):
        if self.process is not None:
            raise ControlError("already running")
        self.data_dir.mkdir(parents=True, exist_ok=True)
        env = dict(os.environ, FILMCRAFT_CONTROL_TOKEN=self.token)
        env.pop("FILMCRAFT_CONTROL_PORT", None)
        argv = [str(self.binary), "--control", str(self.port), "--control-input-only",
                "--data-dir", str(self.data_dir), "--no-recover", *self.args]
        out = open(self.log, "ab") if self.log else subprocess.DEVNULL
        self.started = time.monotonic()
        self.process = subprocess.Popen(argv, env=env, stdout=out, stderr=out, stdin=subprocess.DEVNULL)
        if self.log:
            out.close()
        return self.started

    def wait_listening(self, timeout=180.0):
        deadline = time.monotonic() + timeout
        while time.monotonic() < deadline:
            if self.process.poll() is not None:
                raise ControlError(f"the app exited with {self.process.returncode}")
            try:
                self.client.connect()
                self.client.call("ui.inspect")
                return time.monotonic()
            except (OSError, ControlError):
                self.client.close()
                time.sleep(0.05)
        raise ControlError("the control channel did not open")

    def stop(self, timeout=20.0):
        if self.process is None:
            return
        try:
            self.client.call("app.quit")
        except (OSError, ControlError):
            pass
        self.client.close()
        try:
            self.process.wait(timeout)
        except subprocess.TimeoutExpired:
            self.process.terminate()
            try:
                self.process.wait(timeout)
            except subprocess.TimeoutExpired:
                self.process.kill()
                self.process.wait()
        self.process = None


def free_port():
    for port in PORTS:
        with socket.socket() as probe:
            if probe.connect_ex(("127.0.0.1", port)) != 0:
                return port
    raise ControlError("ports 9900-9909 are all in use")
