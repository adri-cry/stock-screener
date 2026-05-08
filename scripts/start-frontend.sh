#!/bin/bash
set -e

source .env 2>/dev/null || true

echo "Starting frontend di http://localhost:3000 ..."
cd frontend
npm run dev
