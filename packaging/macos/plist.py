import base64
import os
import plistlib
import sys
import tomllib
from pathlib import Path

version = tomllib.loads(Path("Cargo.toml").read_text())["workspace"]["package"]["version"]
# Releases get the key from the Actions variable that belongs to the secret. Any
# other build gets a random one, so that it takes no updates.
key = os.environ.get("SPARKLE_PUBLIC_KEY") or base64.b64encode(os.urandom(32)).decode()
Path(sys.argv[1]).write_bytes(plistlib.dumps({
    "CFBundleIdentifier": "io.github.mtandersson.Solgame",
    "CFBundleName": "Solgame",
    "CFBundleExecutable": "Solgame",
    "CFBundlePackageType": "APPL",
    "CFBundleIconFile": "Solgame",
    "CFBundleShortVersionString": version,
    "CFBundleVersion": version,
    "LSMinimumSystemVersion": "12.0",
    "NSHighResolutionCapable": True,
    "SUFeedURL": "https://github.com/mtandersson/solgame/releases/latest/download/appcast.xml",
    "SUPublicEDKey": key,
    "SUEnableAutomaticChecks": True,
    "SUAutomaticallyUpdate": True,
    "SUVerifyUpdateBeforeExtraction": True,
}))
