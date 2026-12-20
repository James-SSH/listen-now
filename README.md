# Listen Now

### Why?
I was looking around and since Last.FM went paid, I still wanted a way to show what I was listening to on YTM.

Listenbrainz while very good and I can see the application, was far too heavy for my application.

## Build
### Release
```shell
cargo b -r
```

### Debug
```shell
cargo b
```

## Installation
The intended flow for this project is as follows.

WebScrobbler -> Server -> Discord

### WebScrobbler
WebScrobbler can be found at https://github.com/web-scrobbler/web-scrobbler, I am **not** affiliated with the devs.


### Server
Server should be installed as a Unit/Service
```ini
[Unit]
description="Listen Now Server"

[Service]
Type=exec
ExecStart="/path/to/binary"

[Install]
WantedBy=default.target
```

Install this as a user service at $HOME/.config/systemd/user/listennow.service

Enable it
```shell
systemctl --user enable listennow.service
```

Start it
```shell
systemctl --user start listennow.service
```

### Discord
I primarily use Equicord as by modded discord client of choice so I've written it for that. The catch is that userplugins need to be compiled with the application. Follow the instructions on how to do that here: https://docs.equicord.org/plugins/