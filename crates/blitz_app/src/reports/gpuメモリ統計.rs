//! @explain レンダラーのVulkanメモリ確保の統計(現在確保数・最大同時確保数・デバイス上限・用途別の現在量)を表示する。

pub(crate) fn print_gpuメモリ統計(統計: &blitz_render::GPUメモリ統計) {
    println!("Vulkanメモリ確保:");
    println!("  現在確保数: {}", 統計.現在確保数());
    println!("  最大同時確保数: {}", 統計.最大同時確保数());
    println!("  デバイス上限: {}", 統計.デバイス上限());
    println!("  用途別現在量:");
    for 確保量 in 統計.用途別確保量() {
        println!("    {}: {} bytes", 確保量.用途().名称(), 確保量.バイト数());
    }
}
