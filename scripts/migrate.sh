#!/bin/bash
set -e

source .env 2>/dev/null || true
DATABASE_URL=\${DATABASE_URL:-"postgresql://screener:screener123@localhost:5432/screener_db"}

echo "Menjalankan migrations..."
cd backend
sqlx migrate run --database-url "$DATABASE_URL"
echo "Migrations selesai."
