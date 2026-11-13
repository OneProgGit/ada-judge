 <escape><p align="center">
  <img src="brand/ada-judge.png" alt="ada-judge logo" width="180">
</p>

<h1 align="center">ada-judge</h1>

<p align="center">
  A powerful competitive programming contest management and judging system.
</p>

<p align="center">
  <a href="https://codeberg.org/oneprog/ada-judge">
    <img src="https://img.shields.io/gitea/stars/oneprog/ada-judge?gitea_url=https://codeberg.org&style=for-the-badge&logo=codeberg" alt="Stars">
  </a>
  <a href="https://codeberg.org/oneprog/ada-judge/releases">
    <img src="https://img.shields.io/gitea/v/release/oneprog/ada-judge?gitea_url=https://codeberg.org&style=for-the-badge" alt="Latest release">
  </a>
  <a href="https://codeberg.org/oneprog/ada-judge/releases">
    <img src="https://img.shields.io/gitea/v/release/oneprog/ada-judge?gitea_url=https://codeberg.org&style=for-the-badge&include_prereleases&label=pre-release" alt="Latest pre-release">
  </a>
  <a href="https://codeberg.org/oneprog/ada-judge/commits/branch/master">
    <img src="https://img.shields.io/gitea/last-commit/oneprog/ada-judge?gitea_url=https://codeberg.org&style=for-the-badge" alt="Last commit">
  </a>
  <img src="https://img.shields.io/badge/license-MIT-blue?style=for-the-badge" alt="MIT License">
</p>

---

## Overview

**ada-judge** is a competitive programming contest management and judging system designed to be fast, flexible and reliable. It provides the infrastructure needed to organize programming contests, evaluate submissions and track their results in real time.

## Features

- **Built with Rust** — performance and memory safety without compromising reliability.
- **Simple configuration** — define problems using TOML with [`aj-cli`](https://git.oneprog.org/aj-cli), then upload them through the [web interface](https://github.com/OneProgGit/aj-web).
- **Flexible judging** — supports multiple problem types, including interactive and run-twice problems, subgroup merging and per-test scoring.
- **Real-time updates** — monitor contests, submissions, leaderboards and other activity as it happens.
- **Permissive licensing** — distributed under the MIT license.

## Getting started

### Prerequisites

Make sure [Docker](https://docs.docker.com/get-started/get-docker/) and the Docker Compose plugin are installed:

```bash
docker --version
docker compose version
```

### 1. Clone the repository

```bash
git clone https://codeberg.org/oneprog/ada-judge.git
cd ada-judge
```

### 2. Configure environment variables

Create a `.env` file in the project root:

```env
# PostgreSQL configuration
POSTGRES_USER=
POSTGRES_PASSWORD=
POSTGRES_DB=

# Redis configuration
REDIS_PASSWORD=
REDIS_USER=
REDIS_USER_PASSWORD=

# JWT configuration
JWT_SECRET=
JWT_EXP_HOURS=

# Sandbox image
SANDBOX_IMAGE=

# Number of parallel workers
WORKERS_COUNT=

# Maximum number of in-flight requests per worker (default: 1)
CONCURRENCY=

# Logging level (default: info)
LOG_LEVEL=

# Restart delay for testers
WORKER_RESTART_DELAY_SECS=

# Trusted reverse proxy IPs (optional; e.g. Nginx or Caddy)
TRUSTED_PROXIES=

# Maximum PostgreSQL listener reconnect delay
POSTGRES_MAX_BACKOFF=

# Database URL (development only)
DATABASE_URL=postgres://${POSTGRES_USER}:${POSTGRES_PASSWORD}@127.0.0.1:1111/${POSTGRES_DB}
```

### 3. Prepare the submissions directory

Create the directory used to store submission-related environments:

```bash
mkdir -p submissions_envs
```

### 4. Start the services

Run the following command to start `ada-judge`:

```bash
DOCKER_GID=$(stat -c '%g' /var/run/docker.sock) docker compose up -d
```

That's it! Your `ada-judge` instance should now be up and running.

## Documentation

More detailed documentation is available at **[aj-book.oneprog.org](https://aj-book.oneprog.org)**.

Currently, the documentation is available in Russian only.</escape>