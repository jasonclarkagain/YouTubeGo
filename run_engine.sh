#!/bin/bash
# Force the system to use the Nvidia Proprietary ICD
export VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/nvidia_icd.json

# Add Nvidia libraries to the path so the loader finds libGLX_nvidia
export LD_LIBRARY_PATH=$LD_LIBRARY_PATH:/usr/lib/x86_64-linux-gnu/nvidia

# Run the project
cd ~/Desktop/YouTubeGo/contentguard-backend
cargo run
