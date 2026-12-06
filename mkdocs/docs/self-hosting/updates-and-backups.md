# Updates and backups

## Where your data lives

With the built-in database, everything is in the folder mounted at `/data`, which is `./data` in the [install guide](install.md):

- `typserif.db` and the files next to it hold accounts, documents, versions, settings and uploaded files.
- `git-cache` holds partial clones used by [Git sync](../guide/git.md) for servers other than GitHub and GitLab. It does not need a backup; it is fetched again when missing.

If you use [PostgreSQL or MySQL](databases.md), your data is in that database instead. If you use [object storage](scaling.md#object-storage), uploaded files are in your bucket.

## Backing up

!!! note "Installed before the new name?"
    The commands below use `typserif` for the service, database user and database. If your `docker-compose.yml` still says `typstdrive`, use that name instead. See [moving from TypstDrive](#moving-from-typstdrive).

### Built-in database

The simplest safe backup is to stop Typserif for a moment and copy the folder:

```bash
docker compose stop typserif
cp -r data "backup-$(date +%F)"
docker compose start typserif
```

To back up without stopping, use SQLite's own backup command inside the container. It makes a consistent copy while Typserif keeps running, and saves it as `data/typserif-backup.db`:

```bash
docker compose exec typserif sqlite3 /data/typserif.db ".backup '/data/typserif-backup.db'"
```

### PostgreSQL

```bash
docker compose exec db pg_dump -U typserif typserif > typserif-backup.sql
```

### MySQL and MariaDB

```bash
docker compose exec mysql mysqldump -u typserif -p typserif > typserif-backup.sql
```

!!! tip
    Keep backups on a different machine or disk than the server, and keep more than one. Test a restore now and then.

## Restoring

1. Stop Typserif with `docker compose down`.
2. Put the backup back: copy the folder or `typserif.db` back into `data`, or load the SQL file into an empty database.
3. Start Typserif with `docker compose up -d`.

Keep the same `COOKIE_SECRET`, or everyone has to sign in again and enter their Zotero keys and Git tokens again, because those are encrypted with it.

## Updating

1. Make a backup.
2. Download the new version and restart:

    ```bash
    docker compose pull
    docker compose up -d
    ```

Typserif upgrades its database automatically when it starts. Older versions may not work with an upgraded database, so go back to an older version only together with a backup made before the update. **Site Settings → System → About** shows the version you are running, and the drive sidebar tells you when a newer release is available.

To stay on a specific version instead of always the newest, replace `latest` in the image name with a version tag from the [releases page](https://github.com/SirBlobby/Typserif/releases).

## Moving from TypstDrive

Typserif used to be called TypstDrive. From 2.4.1 the repository is [SirBlobby/Typserif](https://github.com/SirBlobby/Typserif) and the image is `ghcr.io/sirblobby/typserif`.

1. Make a backup.
2. In `docker-compose.yml`, change the image to `ghcr.io/sirblobby/typserif:latest`.
3. Run `docker compose pull` and `docker compose up -d`.

What happens to existing data:

| | What changes |
|---|---|
| Built-in database | On start, `/data/typstdrive.db` is renamed to `/data/typserif.db`. This only happens when `DATABASE_URL` is not set, or points at `typserif.db`, and `typserif.db` does not exist yet. If you set `DATABASE_URL` to `typstdrive.db` yourself, it is used as it is. |
| Object storage | New files go into the `typserif` folder of the bucket. Files already in the `typstdrive` folder are still read from there and cleaned up when unused. If you set `S3_PREFIX`, nothing changes. |
| Redis | Channels start with `typserif`. Update all servers at once, or set `REDIS_CHANNEL_PREFIX=typstdrive` until they are all updated. |
| PostgreSQL and MySQL | Nothing changes. The database keeps its name. |
| Packages | Imports that start with `@typstdrive` keep working. |
