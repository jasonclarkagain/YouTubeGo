#!/bin/bash

cd ~/Desktop/YouTubeGo/contentguard-backend

echo "🐳 Building with Docker (most reliable)..."
docker build -t contentguard .

if [ $? -eq 0 ]; then
    echo "✅ Docker build successful!"
    echo ""
    echo "🚀 Starting server on http://localhost:8080"
    docker run --rm -p 8080:8080 contentguard
else
    echo "❌ Docker build failed. Quick alternative:"
    echo ""
    echo "📦 Installing frontend dependencies with --force..."
    cd ~/Desktop/YouTubeGo/app
    npm install --force --no-audit --no-fund
    npm run dev
fi
