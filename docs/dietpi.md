<!--
The Skrongle mini entry for DietPi-Docs, kept here until DietPi takes the title.
`aSOFTWARE_DOCS` will point at its anchor, #skrongle-mini.

To put it into DietPi-Docs, copy everything from "## Skrongle mini" to the end into
the category page the maintainers choose, then make three changes so it matches
its neighbours there:

1. Each `###` section becomes a tab: `=== "Access to the web interface"`, with
   the section's text indented four spaces. The section names are already
   DietPi's tab names.
2. Replace the comment under the URL with DietPi's Avahi snippet:
   `--8<---------- "snippet-includes/AvahiDaemon-WebInterface-access_infoblock.md"`
3. Add a screenshot of the course home under the description, as
   `../assets/images/dietpi-software-<category>-skrongle.png`, with the
   `{: width="…" height="…" loading="lazy"}` attributes the other entries use.
-->

# Skrongle mini on DietPi

This page holds two things: the facts a DietPi maintainer needs to judge the
request, and the entry for the DietPi documentation, which starts at
[Skrongle mini](#skrongle-mini).

## For DietPi maintainers

| | |
|---|---|
| What it is | A learning web app for a household or a class: lessons, quizzes, short practice sessions, games and flashcards. Spanish, French and a tutorial course for the app are included, and people can write or upload their own |
| Install | One release tarball per architecture, checked against the SHA-256 published beside it and unpacked to `/opt/skrongle`. [`deploy/dietpi-install.sh`](https://github.com/alexbeeken/skrongle-mini/blob/main/deploy/dietpi-install.sh) is the whole install, in twelve commented steps. Running it again updates |
| Dependencies | `curl`, for the download. It needs no web server, database server or language runtime; SQLite is compiled in |
| Architectures | ARMv6, ARMv7, ARMv8 and x86_64. There is no RISC-V build. On ARMv6 boards (Raspberry Pi 1, Zero, Zero W) sign-in is slow |
| Port | 7576, TCP. 80 on a classroom box ([`deploy/classroom-install.sh`](https://github.com/alexbeeken/skrongle-mini/blob/main/deploy/classroom-install.sh) moves it; the Pi is then its own Wi-Fi, with `hostapd` and `dnsmasq`, which the package itself does not install) |
| Service | `skrongle.service`, running as the system user `skrongle`, limited to 64 MB of memory (`MemoryMax`) and sandboxed by systemd |
| Data | `/mnt/dietpi_userdata/skrongle` |
| Settings | `/etc/skrongle/env`, optional |
| Size on a Raspberry Pi Zero 2 W | A binary of about 15 MB. About 16 MB of memory idle and about 21 MB in use |
| Outside services | None needed. The AI features are optional and use provider keys the owner supplies |
| Uninstall | `dietpi-software uninstall skrongle` removes everything: the program, the unit, the user and group, the data and the settings. Our own reference script (`dietpi-install.sh --uninstall`) keeps the data and settings unless given `--purge` |
| First start | Measured on v0.4.0: the port answers 0.2 to 0.3 s after the process starts on a native arm64 container, 1.3 to 1.8 s under QEMU for amd64 and armv7, and 1.9 to 2.4 s for armv6; one armv7 run took 7.0 s on a busy host. A second start takes about the same: the time is in start-up work, not in a one-off first-run step. These are on a fast laptop, so a slower CI runner needs a larger margin |
| Licence | AGPL-3.0 |

What a release may change for a packager, and what it will not, is in the
[packaging contract](packaging). To try the install on a DietPi system today:

```sh
curl -fsSLO https://raw.githubusercontent.com/alexbeeken/skrongle-mini/main/deploy/dietpi-install.sh
sudo sh dietpi-install.sh
```

`sudo sh dietpi-install.sh --uninstall` removes it again and keeps the data (`--purge` removes that too). The script also starts the service and prints the owner link at the end; under `dietpi-software` you print it yourself (see "First run setup" below).

## Skrongle mini

Skrongle mini is a learning app for a household or a class, with a web interface. It teaches
from courses written as JSON files: lessons, adaptive quizzes, five-minute
practice sessions, games and flashcards. Spanish,
French and a tutorial course for the app are included. It is one program and one SQLite file, so no web
server or database server is required.

It holds up to 50 accounts, each signed in on up to 4 devices.

### Access to the web interface

The web interface is accessible via TCP port **7576**:

- URL: `http://<your.IP>:7576`

<!-- DietPi's Avahi snippet goes here: reaching it as http://<hostname>.local:7576 -->

### First run setup

Skrongle mini sends no e-mail, so it cannot send a sign-up link. The first
account is the owner's, and you make it with a one-time owner link. After the
install, print it:

```sh
sudo /opt/skrongle/skrongle owner-link --service
```

It prints:

```
Owner link, to make your own account (the owner's):
http://<hostname>.local:7576/register?invite=<token>

This is a new link: it replaces any earlier one, including the one in the server log. Whoever opens it first claims the server.
```

Open the link in a browser on another computer. It works once. Until you open
it, `/register` only says that the server has no owner yet. If the link is
lost, run the command again: the new link replaces the earlier one, which
stops working.

The link names the machine as `<hostname>.local` unless `SKRONGLE_PUBLIC_URL`
is set in `/etc/skrongle/env`. If that name does not open, put the IP address
in its place. After the owner's account exists, the owner invites each person
from the *Manage Users* page, one link per person, and `/register` stays
closed to everyone else.

### External access

!!! attention "Keep it off the internet"
    Skrongle is built for people who know whoever runs it. Do not forward
    port 7576 from your router. For access away from home, use a VPN such as
    [Tailscale](https://dietpi.com/docs/software/vpn/#tailscale) or
    [WireGuard](https://dietpi.com/docs/software/vpn/#wireguard), and turn on
    two-factor sign-in for the owner under *Profile* > *Two-factor
    authentication*.

### AI features

The AI tutor and course generation are optional. They use your own provider
key: Anthropic, OpenAI, Google, DeepSeek, Mistral, xAI, OpenRouter, or an
Ollama-compatible server on your network. The owner pastes a key on the
*Manage Users* page. Without a key the AI features stay hidden and everything
else works.

### Directories

- Program: `/opt/skrongle`
- Data: `/mnt/dietpi_userdata/skrongle`

The data directory holds `learn.db` (accounts, progress, courses made in the
app, and the saved AI keys, encrypted), its `-wal` and `-shm` files, and
`learn.db.key`, the key that decrypts the saved AI keys. Back up the whole
directory with the service stopped, or use `sqlite3`'s `.backup` for the
database. It must be on a local disk; SQLite does not work safely on an NFS
or SMB mount.

### Configuration

Settings are environment variables in `/etc/skrongle/env`, one `NAME=value`
per line. All are optional. Restart the service after a change:

```sh
sudo systemctl restart skrongle
```

| Variable | Default | Meaning |
|---|---|---|
| `SKRONGLE_BIND` | `0.0.0.0:7576` | Listen address and port |
| `SKRONGLE_PUBLIC_URL` | (none) | The address people use, for the links it shows |
| `SKRONGLE_SIGNUP` | `invite` | Who may make an account |
| `SKRONGLE_LOG` | `info` | `error`, `warn`, `info`, `debug` or `trace` |

The [self-hosting reference](https://github.com/alexbeeken/skrongle-mini/blob/main/docs/self-hosting.md#configuration)
lists the rest.

### Service control

```sh
systemctl status skrongle
sudo systemctl start skrongle
sudo systemctl stop skrongle
sudo systemctl restart skrongle
```

### View logs

```sh
journalctl -u skrongle
```

To check the install:

```sh
sudo /opt/skrongle/skrongle doctor --service
```

It prints the version, the settings in use and the free disk and memory, and
marks anything wrong with a `PROBLEM:` line. It never prints a secret.

### Update

You can update Skrongle mini by reinstalling it. Your data and settings are
preserved by this:

```sh
dietpi-software reinstall skrongle
```

Read the release's section in the
[changelog](https://github.com/alexbeeken/skrongle-mini/blob/main/CHANGELOG.md)
first.

!!! note "Going back to an older version"
    A newer version may upgrade the database, and an older version then
    refuses to open it. Copy the data directory before an update if you may
    want to go back.

### Uninstall

```sh
dietpi-software uninstall skrongle
```

This removes everything: the program in `/opt/skrongle`, the service unit,
the `skrongle` user and group, the data in `/mnt/dietpi_userdata/skrongle`
and the settings in `/etc/skrongle`. The accounts, progress and courses
made in the app go with it, and this cannot be undone.

!!! warning "Back up first"
    Copy `/mnt/dietpi_userdata/skrongle` somewhere safe before you uninstall
    (see "Directories" above for how). A later install starts empty.

***

Official documentation: <https://github.com/alexbeeken/skrongle-mini/blob/main/docs/self-hosting.md>  
Source code: <https://github.com/alexbeeken/skrongle-mini>  
License: [AGPL-3.0](https://github.com/alexbeeken/skrongle-mini/blob/main/LICENSE)
