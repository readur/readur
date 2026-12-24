# Migration Guide

This page covers the migrations Readur actually supports: upgrading Readur itself, upgrading or moving PostgreSQL, moving local document storage to S3, moving to another server or platform, and bringing existing documents into Readur.

Before any of them, take a backup of the database and the document files (see [Backup and Recovery](backup-recovery.md)). Every rollback described below is "restore the backup".

## Upgrading Readur

### How schema migrations work

Database schema changes ship as SQL files in the `migrations/` directory of the source tree and are compiled into the `readur` binary. Every time the server starts, it compares them with the `_sqlx_migrations` table in the database and applies the missing ones in order, before it starts serving requests. There is no separate migration command to run and no way to skip or undo a migration.

The startup log lists each migration as `APPLIED` or `PENDING` and ends with `SQLx migrations completed successfully`. If a migration fails, the log shows `CRITICAL: SQLx migrations failed!` with the error, and the server exits; fix the cause (often database permissions or disk space) and start it again. See [Migration Troubleshooting](administration/migration-troubleshooting.md) for common problems.

Because migrations only go forward, a database that a newer Readur has migrated is not accepted by an older Readur: the older version refuses to start because the database contains migrations it does not know.

### Docker Compose

1. Read the release notes (`CHANGELOG.md` in the repository, or the GitHub release) for the versions you are skipping.
2. Back up the database and the upload directory.
3. Update and restart:

   If you run the published image (`ghcr.io/readur/readur`), set the new tag in `docker-compose.yml` (for example `ghcr.io/readur/readur:3.1.3`; `latest` follows releases, `main` follows the development branch), then:

   ```bash
   docker compose pull readur
   docker compose up -d readur
   ```

   If you build from the repository (the bundled `docker-compose.yml` uses `build: .`):

   ```bash
   git pull
   docker compose build readur
   docker compose up -d readur
   ```

4. Watch the startup log until the server is up, then check the health endpoint:

   ```bash
   docker compose logs -f readur
   curl -f http://localhost:8000/api/health
   ```

Pin a version tag rather than `latest` if you want upgrades to happen only when you decide.

### Helm

Set the image tag and upgrade the release:

```bash
helm upgrade readur ./charts/readur --reuse-values \
  --set controllers.main.containers.readur.image.tag=3.1.3
```

The new pod applies the migrations when it starts. The chart keeps the generated admin password and the `<release>-auth` Secret across upgrades (see [Helm Chart Values](configuration-reference.md#helm-chart-values)).

### Rolling back an upgrade

1. Stop the new version.
2. Restore the database dump taken before the upgrade (see [Full database restore](backup-recovery.md#full-database-restore)).
3. Start the previous version (previous image tag or git revision).

Documents added after the backup are not in the restored database; their files stay in storage without a database record.

## Upgrading PostgreSQL

Readur needs no changes when PostgreSQL gets a new major version, but the data directory has to be converted: a new PostgreSQL major version cannot start on the old one's data directory. The bundled `docker-compose.yml` uses `postgres:18`. Follow [Upgrading PostgreSQL](postgres-upgrade.md) for the dump-and-restore procedure with Docker.

## Moving to Another Database Server

1. Stop the Readur server.
2. Dump the old database and restore it on the new server:

   ```bash
   pg_dump "postgresql://readur:password@old-db.example.com:5432/readur" -Fc -f readur.dump
   createdb -h new-db.example.com -U readur -O readur readur
   pg_restore -h new-db.example.com -U readur -d readur --no-owner readur.dump
   ```

3. Point Readur at the new server with `DATABASE_URL` (or the `POSTGRES_HOST`, `POSTGRES_PORT`, `POSTGRES_DB`, `POSTGRES_USER` and `POSTGRES_PASSWORD` variables) and start it.

The schema uses the `pg_trgm` extension; the role that restores the dump must be allowed to create it.

## Moving Document Storage

### Local storage to S3

The `migrate_to_s3` tool uploads locally stored documents to S3 and rewrites their database records to point at the uploaded objects. It is a separate binary built from the source tree; the Docker image does not contain it. Full walk-through: [Storage Migration](administration/storage-migration.md).

1. Back up the database and the upload directory.
2. Stop the Readur server so that no new uploads land in local storage during the migration.
3. On a machine with the source tree, network access to the database and S3, and the upload directory mounted at the same `UPLOAD_PATH` the server used, set the same environment as the server plus the S3 settings:

   ```bash
   export DATABASE_URL=postgresql://readur:password@db.example.com:5432/readur
   export UPLOAD_PATH=/srv/readur/uploads
   export S3_ENABLED=true
   export S3_BUCKET_NAME=readur-documents
   export S3_ACCESS_KEY_ID=your-access-key
   export S3_SECRET_ACCESS_KEY=your-secret-key
   export S3_REGION=us-east-1
   # For MinIO and other S3-compatible services:
   export S3_ENDPOINT_URL=https://minio.example.com
   ```

4. See what would be migrated:

   ```bash
   cargo run --release --bin migrate_to_s3 -- --dry-run
   ```

5. Run it:

   ```bash
   cargo run --release --bin migrate_to_s3 -- --enable-rollback
   ```

6. Add the same S3 variables to the server's configuration and start it.

The tool's options (from `src/bin/migrate_to_s3.rs`):

| Option | Effect |
|--------|--------|
| `-d`, `--dry-run` | List the documents that would be migrated, change nothing |
| `--delete-local` | Delete each local file (and its thumbnail and processed image) after a successful upload |
| `-l`, `--limit <N>` | Migrate at most N documents |
| `-u`, `--user-id <UUID>` | Only migrate this user's documents |
| `--enable-rollback` | When a document fails, point every document migrated in this run back at its original local path, delete the uploaded objects and stop. This only helps while the local files still exist, so do not combine it with `--delete-local` |
| `--resume-from <DOCUMENT_ID>` | Start at this document (documents are taken oldest first) instead of at the oldest |

Documents whose path already starts with `s3://` are skipped. The tool writes the migrated and failed documents to `migration_state.json` in the current directory (and rollback problems to `rollback_errors.json`); without `--enable-rollback` it carries on past failed documents and lists them there. Keep the local files (do not use `--delete-local`) until you have checked that documents open after switching the server to S3.

The tool goes through every local document in one run, oldest first, however many there are; a second run finds only what is still local.

### S3 to a different bucket or provider

Readur stores each document's object key, not the bucket, in the database. To move to another bucket, copy every object with its key unchanged, then change `S3_BUCKET_NAME` (and `S3_ENDPOINT_URL`, `S3_REGION` and the credentials if the provider changes) and restart Readur. Any S3 copy tool works, for example:

```bash
rclone sync oldremote:readur-documents newremote:readur-documents-new
```

Stop Readur during the copy, or run a final sync after stopping it, so that no upload is missed.

### S3 back to local storage

There is no tool for this direction. Documents uploaded to S3 keep `s3://` paths in the database, and turning S3 off does not change them.

## Moving to a New Server

1. Install Readur on the new server with the same configuration (see the [Installation Guide](installation.md)), but do not start it.
2. Stop Readur on the old server.
3. Move the database (dump and restore as above, or move the PostgreSQL data volume as a whole if both servers run the same PostgreSQL major version).
4. Copy the upload directory to the new `UPLOAD_PATH`. Readur stores local paths in the database, so mount the directory at the same path inside the container (`/app/uploads` in the Docker image) or set the same `UPLOAD_PATH` as before. With S3 storage there is nothing to copy.
5. Keep the same `JWT_SECRET` if you set one. If you did not, the generated key is in the database and moves with it.
6. Start Readur and check `GET /api/health`, log in, and open a few documents.

### Docker Compose to Kubernetes

The steps are the same, with the Helm chart (`charts/readur`) on the receiving end:

- The chart does not deploy PostgreSQL. Restore the dump into the database you give it through the `DATABASE_URL` environment variable.
- Documents go on the `uploads` PersistentVolumeClaim, mounted at `/app/uploads` like in the Docker image. Copy the files into it, for example with `kubectl cp` into a running pod, or use S3 storage instead.
- To keep a `JWT_SECRET` you set yourself, put it in the chart's `auth.jwtSecret` value or in a Secret named by `auth.existingSecret`.

## Bringing Existing Documents into Readur

Readur has no importer for other document management systems. Existing files come in the same ways as new ones, and get OCR on the way:

- **Upload** in the web interface or with `POST /api/documents` (see the [File Upload Guide](file-upload-guide.md)).
- **Watch folder:** copy the files into `WATCH_FOLDER` (see [Watch Folder](WATCH_FOLDER.md)). Only extensions in `ALLOWED_FILE_TYPES` are imported.
- **Sources:** let Readur sync a WebDAV share, a local folder or an S3 bucket (see the [Sources Guide](sources-guide.md)).
- **`batch_ingest`:** a developer tool in the source tree that imports a whole directory for one user: `cargo run --release --bin batch_ingest -- /path/to/files --user-id <UUID>` (add `--monitor` to follow progress). It reads the same environment as the server (see [CLI Tools](administration/cli-tools.md)).

### Bringing Tags and Custom Fields

There is still no importer for tags, folders or custom fields: no tool reads another system's database or export file. You can carry them over yourself with a script that calls the API. This outline moves one invoice. Save the three blocks as one Bash script; it needs `curl` 7.76 or later, `jq` and a personal [API key](user-guide.md#api-keys).

1. Create the labels and the metadata fields, unless they exist already. A field with a `label_id` applies only to documents with that label; without one it applies to all your documents.

   ```bash
   set -euo pipefail
   base=https://readur.example.com
   token=readur_pat_YOUR_KEY_HERE

   # Prints the answer. On an error status, prints it to stderr and fails.
   api() {
     local answer
     answer=$(curl -sS --fail-with-body -H "Authorization: Bearer $token" \
       -H "Content-Type: application/json" "$@") || { echo "$answer" >&2; return 1; }
     echo "$answer"
   }

   # label NAME: the ID of that label, created if missing
   label() {
     local all id body
     all=$(api "$base/api/labels") || return 1
     id=$(jq -r --arg name "$1" '.[] | select(.name == $name) | .id' <<<"$all")
     if [ -z "$id" ]; then
       body=$(jq -n --arg name "$1" '{name: $name}')
       all=$(api "$base/api/labels" -d "$body") || return 1
       id=$(jq -r .id <<<"$all")
     fi
     echo "$id"
   }

   # field NAME TYPE [LABEL_ID]: the ID of that field, created if missing
   field() {
     local all id body
     all=$(api "$base/api/metadata/fields") || return 1
     id=$(jq -r --arg name "$1" --arg label "${3:-}" \
       '.[] | select(.name == $name and (.label_id // "") == $label) | .id' <<<"$all")
     if [ -z "$id" ]; then
       body=$(jq -n --arg name "$1" --arg type "$2" --arg label "${3:-}" \
         '{name: $name, field_type: $type} + if $label == "" then {} else {label_id: $label} end')
       all=$(api "$base/api/metadata/fields" -d "$body") || return 1
       id=$(jq -r .id <<<"$all")
     fi
     echo "$id"
   }

   invoices=$(label "Invoices")
   supplier=$(field "Supplier" text)
   amount=$(field "Amount" number "$invoices")
   dated=$(field "Invoice date" date "$invoices")
   ```

2. Upload each file and keep its document ID, then add the label. For documents that are already in Readur, set `document` to their ID and only add the label:

   ```bash
   # upload FILE: the ID of the new document, or of the one that already has this content
   upload() {
     local answer status
     answer=$(curl -sS -w '\n%{http_code}' -H "Authorization: Bearer $token" \
       -F "file=@\"$1\"" "$base/api/documents") || return 1
     status=${answer##*$'\n'}
     answer=${answer%$'\n'*}
     case $status in
       200) jq -r '.warnings[]?' <<<"$answer" >&2; jq -r .id <<<"$answer" ;;
       409) jq -er 'select(.code == "UPLOAD_CONFLICT") | .error[-36:]' <<<"$answer" ;;
       *) echo "$1: $answer" >&2; return 1 ;;
     esac
   }

   document=$(upload "invoice-1001.pdf")
   api -X POST "$base/api/labels/documents/$document/labels/$invoices"
   ```

3. Set the values. The document must have the label by now, or the label's fields are refused. Numbers use a decimal point and no quotes, dates are `YYYY-MM-DD`:

   ```bash
   values=$(jq -n --arg supplier "$supplier" --arg amount "$amount" --arg dated "$dated" \
     --arg supplier_value "Example Supplies Ltd" \
     --argjson amount_value 1234.56 \
     --arg dated_value "2026-08-14" \
     '{values: [
        {field_id: $supplier, value: $supplier_value},
        {field_id: $amount, value: $amount_value},
        {field_id: $dated, value: $dated_value}
      ]}')
   api -X PATCH "$base/api/metadata/documents/$document" -d "$values"
   ```

Repeat steps 2 and 3 for each document. You need not wait for OCR. The script can be run again after an interruption: it finds existing labels and fields by name, takes the ID of a file you already uploaded from the `409 Conflict` answer, and sets the same values again, which is harmless. Two records with an identical file share one document, so the values of the second replace those of the first. Leave out a field that has no value: an empty text is refused, and then nothing in the request is saved.

Also read the `warnings` that the script prints for an upload, which say when a document was not queued for OCR. The [API Reference](api-reference.md#document-metadata) has the value formats, the limits, the error codes and the request that sets one value on many documents.
