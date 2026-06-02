#!/bin/sh
# 简易健康检查脚本 — stdout 输出 true / false
# 检查 MinIO S3 API 是否就绪

URL="${MINIO_HEALTH_URL:-http://127.0.0.1:9000/minio/health/ready}"

if curl -sf "$URL" > /dev/null 2>&1; then
    echo "true"
else
    echo "false"
fi
