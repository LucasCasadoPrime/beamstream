# Extensions

Extensions shared by the community. Each folder is one extension; copy it into Beamstream's
extensions folder to install it:

```sh
scripts/install-extension.sh world-clock
```

which copies `extensions/world-clock` to `~/Library/Application Support/Beamstream/extensions/`.
**Open Extensions Folder** in Beamstream shows that folder.

| Extension | Keyword | What it does | Needs |
|-----------|---------|--------------|-------|
| [Hello World](hello-world) | | The smallest extension, to start from | nothing |
| [World Clock](world-clock) | `time` | The time in cities around the world | nothing |
| [UUID Generator](uuid) | `uuid` | New random UUIDs, pasted or copied | nothing |

To write your own, read [docs/extensions.md](../docs/extensions.md), then add it here with a pull
request: see [CONTRIBUTING.md](../CONTRIBUTING.md).
