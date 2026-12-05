#!/bin/sh
set -e

RCLONE_REMOTE="${CAPIVARA_GDRIVE_REMOTE:-gdrive:capivara-bot-backups}"
BACKUP_INTERVAL="${CAPIVARA_BACKUP_INTERVAL_SECS:-1800}"
DB_FILE="${CAPIVARA_DB:-/data/capivara_public.db}"
SNAP_DIR="${CAPIVARA_SNAPSHOTS:-/data/snapshots}"

if [ -n "$RCLONE_CONF_B64" ]; then
  echo "$RCLONE_CONF_B64" | base64 -d > /tmp/rclone.conf
  export RCLONE_CONFIG=/tmp/rclone.conf

  # Restaura o ultimo aprendizado se o disco do container estiver vazio (ex.: reinicio no Render)
  if [ ! -f "$DB_FILE" ]; then
    echo "[backup] Tentando restaurar capivara_latest.db do Google Drive..."
    rclone copyto "${RCLONE_REMOTE}/capivara_latest.db" "$DB_FILE" --log-level INFO || true
  fi

  # Loop de envio periodico para o Google Drive em segundo plano
  (
    while true; do
      sleep "$BACKUP_INTERVAL"
      rclone copy "$SNAP_DIR" "$RCLONE_REMOTE" --include "*.db" --log-level INFO || true
    done
  ) &
fi

exec /app/bot-server
