# Deployment Guide

Installs PDF Studio on one Linux server with Docker Compose. Images are built and tested by GitHub Actions; the server only downloads them.

```
Internet ── 443 ── Nginx on the server (HTTPS) ── 127.0.0.1:8200 ── web ── api ── postgres
                                                                            processing-worker, cleanup-worker
```

| Service | Task | Memory | CPU |
|---|---|---|---|
| `web` | Nginx with the built frontend, forwards `/api` | 64 MB | 0.5 |
| `api` | HTTP API | 256 MB | 0.5 |
| `processing-worker` | Opens documents | 1400 MB | 1.5 |
| `cleanup-worker` | Deletes expired files | 96 MB | 0.25 |
| `postgres` | Metadata, accounts, statistics | 256 MB | 0.5 |

- These are upper limits, about 2 GB in total. Each service can be watched and restarted on its own.
- Only `web` has a port, and only on `127.0.0.1`. PostgreSQL cannot be reached from outside.
- Documents are in the `job_data` volume. It is not mounted into `web`, and Nginx streams documents without writing them to disk.
- The workers and the database are on a network without internet access. Only the API can connect outward, for the optional AI chat. The application containers run without root, with a read-only file system.

## Checklist

| | Item |
|---|---|
| Server | x86-64, 2 CPU cores, 2.5 GB of memory available, 10 GB of disk free |
| Software | Docker Engine with Compose 2.24 or newer, Git, curl; Nginx and Certbot for a public address |
| Firewall | Open ports: 22, 80, 443. Port 8200 stays closed. |
| DNS | An A record for the domain that points to the server, and an AAAA record only if the server has IPv6 |
| TLS | Certificate from Let's Encrypt, automatic renewal tested |
| Environment | `.env` with its own `POSTGRES_PASSWORD`, readable by the owner only |
| Networks | `10.87.0.0/24`, `10.87.1.0/24`, and `10.87.2.0/24` are not in use: `ip route` |
| Storage | Nothing to prepare. The volume belongs to user 10001, and only that user can read it. |

## 1. Install

On an empty Ubuntu or Debian server, install Docker first with the [official instructions](https://docs.docker.com/engine/install/), then `apt install git curl nginx certbot python3-certbot-nginx`.

```sh
git clone https://github.com/Vegh404/pdf-studio.git /opt/pdf-studio
cd /opt/pdf-studio
cp .env.production.example .env
chmod 600 .env
sed -i "s/^POSTGRES_PASSWORD=.*/POSTGRES_PASSWORD=$(openssl rand -hex 24)/" .env
deploy/deploy.sh
```

`deploy.sh` downloads the images of the checked-out commit, backs up the database, runs the migrations, starts the services, waits until they are healthy, and runs the smoke test. It ends with `Everything works.`

The images of a commit exist once its [build](https://github.com/Vegh404/pdf-studio/actions) has finished. The package must be public, or the server has to sign in with `docker login ghcr.io`.

Changing `POSTGRES_PASSWORD` later has no effect on a database that already exists.

### Admin account

```sh
docker compose run --rm api create-admin <name>
```

The password is shown once.

### AI chat (optional)

The chat helper has prepared answers. To let it answer other questions with AI, create a [Workers AI API token](https://developers.cloudflare.com/workers-ai/get-started/rest-api/) in Cloudflare, add it to `.env`, and run `deploy/deploy.sh` again:

```sh
CLOUDFLARE_ACCOUNT_ID=<account id>
CLOUDFLARE_API_TOKEN=<token>
```

Questions are then sent to Cloudflare; the chat and the privacy page say so. `ASSISTANT_DAILY_LIMIT` (150) keeps usage near the free daily allowance. When the limit is reached or the service fails, the chat falls back to its prepared answers.

### Search engines

The build writes a title and description for each page in both languages, `sitemap.xml`, and `robots.txt`; the texts are in `frontend/src/lib/pages.ts`. Nginx fills in the domain, so nothing has to be configured. Submit `https://<domain>/sitemap.xml` in Google Search Console. The admin pages and the API are marked `noindex`.

## 2. Try it without a domain

From your own computer, open a tunnel and visit <http://localhost:8200>:

```sh
ssh -N -L 8200:127.0.0.1:8200 <user>@<server>
```

Do not open the application to the public without HTTPS. Browsers refuse its cookies over plain HTTP, and documents could be read on the way.

## 3. Domain and HTTPS

1. Create the DNS record and wait until `dig +short pdf.example.com` shows the server.
2. Add the site:

   ```sh
   sed 's/pdf.example.com/<your domain>/' deploy/nginx/site.example.conf > /etc/nginx/sites-available/pdf-studio
   ln -s /etc/nginx/sites-available/pdf-studio /etc/nginx/sites-enabled/
   nginx -t && systemctl reload nginx
   ```

3. Get the certificate. Certbot adds the HTTPS settings and the redirect:

   ```sh
   certbot --nginx -d <your domain> --redirect
   certbot renew --dry-run
   ```

4. When HTTPS works, add this to the `server` block with `listen 443` and reload Nginx:

   ```nginx
   add_header Strict-Transport-Security "max-age=31536000" always;
   ```

5. Check the public address: `deploy/smoke-test.sh https://<your domain>`

If `MAX_UPLOAD_MB` is raised, raise `client_max_body_size` in this site as well.

If another proxy such as a CDN is added in front, Nginx has to take the visitor address from it (`real_ip_header`). Otherwise all visitors share one limit.

## 4. Update

```sh
cd /opt/pdf-studio
git checkout main
git pull
deploy/deploy.sh
```

A document that is being processed gets 30 seconds to finish. Otherwise it is started again by the new worker.

## 5. Roll back

```sh
git log --oneline
git checkout <older commit>
deploy/deploy.sh --no-migrate
```

Migrations only go forward. If the older version does not work with the newer database, also restore the backup that `deploy.sh` made before the update. Return to the newest version with `git checkout main`.

## 6. Backups

`deploy/backup.sh` writes the database to `/opt/backups/pdf-studio` and keeps 14 days. `BACKUP_DIR` and `BACKUP_KEEP_DAYS` change this. Every day at 18:30 UTC, with `crontab -e`:

```cron
30 18 * * * /opt/pdf-studio/deploy/backup.sh >/dev/null
```

- A backup contains accounts, settings, and anonymous statistics. **Documents are never backed up**; file names, processing options, and sessions are left out as well.
- Copy backups to another machine from time to time. A backup on the same server does not survive the loss of that server.
- `deploy/restore.sh <file.dump>` replaces the current database. Everyone has to sign in again.

## 7. Check and operate

| Purpose | Command |
|---|---|
| All services and their health | `docker compose ps` |
| Complete test with sample documents | `deploy/smoke-test.sh` |
| Cleanup worker | `curl -s http://127.0.0.1:8200/api/health/cleanup` |
| Processing worker | `curl -s http://127.0.0.1:8200/api/health/processing` |
| Documents on disk right now | `docker compose exec cleanup-worker ls /data/jobs` |
| Logs | `docker compose logs --tail 100 -f api` |
| Problems that need attention | `docker compose logs \| grep '"alert"'` |
| Memory and CPU | `docker stats --no-stream` |
| Restart one service | `docker compose restart processing-worker` |
| Stop everything, keep the data | `docker compose down` |

- To test the deletion, upload a document, wait for `RETENTION_MINUTES`, and list the folder again two minutes later.
- Services start again after a crash and after a restart of the server, as long as Docker starts at boot: `systemctl is-enabled docker`. They stay off after `docker compose stop` or `down`.
- Each service keeps at most 30 MB of logs. Logs contain no visitor addresses, tokens, or file names. The error log of the Nginx on the server can contain addresses.
- Watch `/api/health/ready`, `/api/health/cleanup`, and `/api/health/processing` with a monitoring service. All three answer `503` when there is a problem.
- After changing `.env`, run `docker compose up -d`.
- For security updates of PostgreSQL, run `docker compose pull postgres && docker compose up -d`. Document engines are updated by a new build of the images.
- Remove old images with `docker image ls ghcr.io/vegh404/pdf-studio` and `docker image rm <id>`. `docker system prune` also affects other applications on the server.

## 8. Troubleshooting

| Symptom | Cause and solution |
|---|---|
| `pull` ends with `denied` or `manifest unknown` | The package is private, or the build of this commit has not finished or has failed |
| `Pool overlaps with other one on this address space` | Choose other values for `FRONTEND_SUBNET` and `BACKEND_SUBNET` |
| `port is already allocated` | Change `HTTP_PORT`, and the address in the Nginx site |
| `api` stays unhealthy, log says `password authentication failed` | `POSTGRES_PASSWORD` was changed after the first start. Put the old value back. |
| `502` from the Nginx on the server | `web` is not running, or the port in the site is wrong |
| `413` on upload | `client_max_body_size` in the site is smaller than `MAX_UPLOAD_MB` |
| Visitors see limits although they did little | All visitors count as one. Check `X-Forwarded-For` in the site and `TRUSTED_PROXIES`. |
| Uploads refused with `STORAGE_FULL` | Less than `MIN_FREE_DISK_MB` is left on the disk |
| Documents wait forever | `processing-worker` is not running. Look at its log. |
| `processing-worker` restarts, `OOMKilled` is `true` in `docker inspect` | `WORKER_MEMORY` is too small for the other worker settings |
| Sign-in does nothing over `http://` | Expected. Use HTTPS or the tunnel to `localhost`. |

## 9. Own images in the frontend

The frontend can be replaced with your own build, for example with a photo that is not in the repository. Build it from the same commit with `npm run build`, copy the content of `frontend/dist` to `/opt/pdf-studio/web`, and create `/opt/pdf-studio/compose.override.yaml`:

```yaml
services:
  web:
    volumes:
      - ./web:/srv/web:ro
```

Files must be readable by everyone (`chmod -R a+rX web`). Then run `docker compose up -d`. Repeat the build with every update.

## 10. Remove

```sh
docker compose down --volumes   # deletes the database and all documents
rm -r /opt/pdf-studio
```
