#!/bin/bash

echo "🧹 Cleaning up bad repository..."
sudo rm -f /etc/apt/sources.list.d/bullseye-backports.list

echo "📦 Updating package lists..."
sudo apt update

echo "🐳 Installing Docker..."
sudo apt install -y docker.io

echo "🚀 Starting Docker service..."
sudo systemctl start docker
sudo systemctl enable docker

echo "👤 Adding user to docker group..."
sudo usermod -aG docker $USER

echo ""
echo "✅ Docker installed! But you need to log out and back in for group changes to take effect."
echo ""
echo "⚡ Quick alternative - Run the frontend NOW while you wait:"
echo "   cd ~/Desktop/YouTubeGo/app"
echo "   npm install --force"
echo "   npm run dev"
echo ""
echo "🔄 After logging back in, run:"
echo "   cd ~/Desktop/YouTubeGo/contentguard-backend"
echo "   docker build -t contentguard ."
echo "   docker run -p 8080:8080 contentguard"
