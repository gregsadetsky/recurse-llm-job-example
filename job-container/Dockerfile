# the container the recurse sparks run gpu jobs in: ubuntu 24.04 with the vulkan loader. on a spark,
# docker adds nvidia's driver when the job starts; there is no gpu driver in the image itself.
# the four display libraries: nvidia's vulkan driver loads them even with no display.
FROM ubuntu:24.04
RUN apt-get update && apt-get install -y --no-install-recommends libvulkan1 vulkan-tools libxext6 libegl1 libgl1 libglx0 && rm -rf /var/lib/apt/lists/*
