# Install on a Raspberry Pi Zero 2 W

All commands run on the [Raspberry Pi Zero 2 W] you want to use for the target
system, unless otherwise noted. It is expected you have already installed a
basic system (Debian-based, like Raspberry Pi OS), for example using the
[Raspberry Pi Imager].

1. **Compile & copy**.

   On your main computer, make sure you have [Rust installed] (at least 1.56.0),
   and run

   ```sh
   cargo install cross --git https://github.com/cross-rs/cross
   cross build --release --target aarch64-unknown-linux-gnu
   ```

   _To add here: something about feature flags._

   Copy the resulting file to your Raspberry Pi

   ```sh
   scp target/aarch64-unknown-linux-gnu/release/phoniebox-rust phoniebox:
   ```

   Note that if `phoniebox-rust` is already running, you may need to
   stop it first using `systemctl --user stop phoniebox-rust`.

2. **Install pulseaudio**

   Pulseaudio is the best choice when you want to use bluetooth (though at
   some point in the future, it will likely be fully replaced by pipewire).

   ```sh
   apt install --no-install-recommends pulseaudio pulseaudio-module-bluetooth
   ```

   You might want additional configuration for specific audio hardware.

3. **Configure**

   On the Raspberry Pi, create `config.toml` (in the user's homedir):

   1. Setup your music directory (copy using scp, or to the SD-card directly).
   2. Configure your RFID scanner(s) (input device(s)).
   3. Configure your actions. Can even be empty, then use `card.txt` in each music folder.

4. **Test**

   Now try to get this fully working.
   Start pulseaudio with `systemctl --user start pulseaudio`, then run
   `./phoniebox-rust -c config.toml`. See if it works, and if a card id shown
   when it is scanned.

5. **Run on boot**

   1. Create the systemd configuration file:
      ```sh
      mkdir -p ~/.config/systemd/user
      cp phoniebox-rust.service ~/.config/systemd/user
      ```
   2. Enable the daemon: `systemctl --user enable phoniebox-rust`
   3. Enable pulseaudio: `systemctl --user enable pulseaudio`
   4. Run this user's services on boot: `loginctl enable-linger`

This expects `phoniebox-rust` to be installed in the user's homedir (as in step 1).

6. **Add music & cards**

   Add music to your music folder (only directly folders under the music directory
   are allowed, no nested paths). Configure your RFID cards, by adding
   to the actions in `config.toml` (alternatively, you can put the card id
   in a folder's `card.txt`).

7. **Make it robust**

   Now you're ready to build it into the enclosure of choice. It is very much
   recommended to make it work in read-only mode (so it can sustain power loss).
   Run `sudo raspi-config` and choose the option to enable it.
   You _may_ want to disable WiFi for security, but be sure you know how to
   enable it again (especialy for the Raspberry Pi Zero, without ethernet).

   More on [overlayfs on RPi]. You can use `overlayfs-chroot` to run commands in
   read-write mode, or temporarily turn it off, do changes, turn it on again
   (though the latter requires rebooting).

   Before doing that, you may also want to see what to disable on the RPi to save power,
   e.g. see [this page on conserving energy], or turn off things in `/boot/firmware/

## Raspberry Pi Codec Zero

To use the [Codec Zero HAT] for audio output, you may need to load some Alsa
settings, see [this page on RPi audio], which also mentions the
[Pi-Codec repostory].

When using the speaker with Pulseaudio (e.g. to also use Bluetooth audio), you may
need to set the mixer device manually, e.g. by disabling the udev-related lines
and adding:
```
load-module module-alsa-sink device=hw:CARD=IQaudIOCODEC,DEV=0 control=Lineout
```

If you want to use both the SPK (mono speaker) and AUX (line-out pins), you
need to configure the mixer correctly.  Both are driven from the DAC.

```
  DAC       -> volume for both
  Lineout   -> volume for speaker, but if mute disables both too
  Headphone -> volume for line-out, but if mute disables line-out too

  Mixout Right DAC Right  -> On = line-out
  Mixout Left DAC Left    -> On = line-out
  HP Jack                 -> On = also needed for line-out
  DAC Mono                -> switch useful for speaker
```


[Rust installed]: https://rust-lang.org/tools/install/
[Raspberry Pi Imager]: https://www.raspberrypi.com/documentation/computers/getting-started.html#raspberry-pi-imager
[Raspberry Pi Zero 2 W]: https://www.raspberrypi.com/products/raspberry-pi-zero-2-w/
[Codec Zero HAT]: https://www.raspberrypi.com/products/codec-zero/
[overlayfs on RPi]: https://www.domoticz.com/wiki/Setting_up_overlayFS_on_Raspberry_Pi
[this page on conserving energy]: https://www.jeffgeerling.com/blogs/jeff-geerling/raspberry-pi-zero-conserve-energy
[this page on RPi audio]: https://www.raspberrypi.com/documentation/accessories/audio.html
[Pi-Codec repository]: https://github.com/raspberrypi/Pi-Codec
