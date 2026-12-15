# Security

## Reporting a vulnerability

Please do not open a public issue for a security problem. Report it privately through GitHub:
on the repository page, open **Security**, then **Report a vulnerability**. You will get an
answer there.

Useful to include: what is affected (game, shell, world generator, tools), how to reproduce
it, and what an attacker could do with it.

## Scope

- The game and its Electron shell.
- The Rust core, including world codes read from players or, later, from other players in
  multiplayer.
- The build and CI setup in this repository.

## Supported versions

The game is in early development: only the latest `main` is supported.
