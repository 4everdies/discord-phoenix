<div align="center">

# discord-phoenix

<img width="900" alt="discord-phoenix" src="https://capsule-render.vercel.app/api?type=rect&color=111111&height=180&section=header&text=discord-phoenix&fontColor=ffffff&fontSize=56&desc=simple%20patcher%20for%20Discord%20Phoenix&descAlignY=72" />

**small rust patcher for discord phoenix on windows**

[![Build](https://img.shields.io/github/actions/workflow/status/4everdies/discord-phoenix/build.yml?style=for-the-badge&label=build)](https://github.com/4everdies/discord-phoenix/actions)
[![Stars](https://img.shields.io/github/stars/4everdies/discord-phoenix?style=for-the-badge&color=7891FF)](https://github.com/4everdies/discord-phoenix/stargazers)
[![Release](https://img.shields.io/github/v/release/4everdies/discord-phoenix?style=for-the-badge&color=7891FF)](https://github.com/4everdies/discord-phoenix/releases)

*if you like it drop a star ⭐️*

</div>

## what is this
discord-phoenix is a tiny patcher i made for Discord Phoenix.
it finds the exe, makes a backup, and patches the access gate.
works on the current windows build i tested.

## showcase

[watch the demonstration](https://files.catbox.moe/mdvbod.mp4)


## how to build
1. clone the repo:
   ```bash
   git clone https://github.com/4everdies/discord-phoenix.git
   ```
2. build it:
   ```bash
   cargo build --release
   ```
3. run it:
   ```powershell
   .\target\release\discord-phoenix.exe
   ```

## usage
```powershell
discord-phoenix.exe --dry-run
discord-phoenix.exe --verify
discord-phoenix.exe --restore
discord-phoenix.exe --target "C:\path\to\Discord.exe"
```

## notes
- backup is created automatically
- if something breaks, use `--restore`
- use at your own risk
