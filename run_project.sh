#!/bin/bash
# Clear GStreamer cache to let it find the hardware decoders
rm -rf ~/.cache/gstreamer-1.0/

echo "--- 1. Testing Vulkan Connection ---"
vulkaninfo --summary | grep "deviceName"

echo "--- 2. Checking for NVDEC (Nvidia Hardware Video Decoding) ---"
gst-inspect-1.0 nvcodec | grep nvh264dec

# Start the Backend
echo "--- 3. Launching ContentGuard Backend ---"
cd ~/Desktop/YouTubeGo/contentguard-backend && cargo run
