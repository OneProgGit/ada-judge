<p align="center">
  <img src="brand/ada-judge.png" alt="ada-judge logo" width="180">
</p>

<h1 align="center">ada-judge</h1>

<p align="center">
  <a href="https://codeberg.org/oneprog/ada-judge">
    <img src="https://img.shields.io/gitea/stars/oneprog/ada-judge?gitea_url=https://codeberg.org&style=for-the-badge&logo=codeberg">
  </a>
  <a href="https://codeberg.org/oneprog/ada-judge/releases">
    <img src="https://img.shields.io/gitea/v/release/oneprog/ada-judge?gitea_url=https://codeberg.org&style=for-the-badge">
  </a>
  <a href="https://codeberg.org/oneprog/ada-judge/releases">
    <img src="https://img.shields.io/gitea/v/release/oneprog/ada-judge?gitea_url=https://codeberg.org&style=for-the-badge&include_prereleases&label=pre-release">
  </a>
  <a href="https://codeberg.org/oneprog/ada-judge/commits/branch/master">
    <img src="https://img.shields.io/gitea/last-commit/oneprog/ada-judge?gitea_url=https://codeberg.org&style=for-the-badge">
  </a>
  <img src="https://img.shields.io/badge/license-MIT-blue?style=for-the-badge">
</p>

`ada-judge` is a fundamentally new competitive programming contests manager and solutions judger.

# Key features
- Built with 🦀 Rust: a blazingly fast and safe programming language
- Easy: problems are configured with TOML using [cli](https://git.oneprog.org/aj-cli) and uploaded using [web interface](https://github.com/OneProgGit/aj-web)
- Powerful: supports different problems' types, including interactive and run-twice, subgroups' merging and per-test scoring
- Real-time: monitor contests, submissions, leaderboards & more
- Permissive license: licensed under the MIT license

# Getting started
At first, make sure that `docker` is installed in your system:
```bash
docker --version
```
Then, clone this repo:
```
git clone https://codeberg.org/oneprog/ada-judge
```
Go to the project's directory and create `.env` file with following fields:
```env
# Postgres profile data
POSTGRES_USER=
POSTGRES_PASSWORD=
POSTGRES_DB=
# Redis profile data
REDIS_PASSWORD=
REDIS_USER=
REDIS_USER_PASSWORD=
# Jwt settings
JWT_SECRET=
JWT_EXP_HOURS=
# Sandbox image name
SANDBOX_IMAGE=
# Number of parallel workers 
WORKERS_COUNT=
# Max number of in-flight requests for each worker (default 1)
CONCURRENCY=
# Logging level (default "info")
LOG_LEVEL=
# Restart delay for testers
WORKER_RESTART_DELAY_SECS=
# Reverse proxys' ips' (optional, if you use reverse proxies, such as nginx or caddy)
TRUSTED_PROXIES=
# Maximum PostgreSQL listener reconnect time
POSTGRES_MAX_BACKOFF=
# Database url (for dev)
DATABASE_URL=postgres://${POSTGRES_USER}:${POSTGRES_PASSWORD}@127.0.0.1:1111/${POSTGRES_DB}
```
After that, create `submissions_envs` directory.
Run `ada-judge` with `docker compose`:
```bash
DOCKER_GID=$(stat -c '%g' /var/run/docker.sock) docker compose up -d
```

Now, you can start using `ada-judge`!

There's also more detailed [documentation](https://aj-book.oneprog.org) available only in Russian.
