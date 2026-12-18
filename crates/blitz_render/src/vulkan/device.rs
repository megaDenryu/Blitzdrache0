//! @explain 論理デバイスとグラフィックスキューの生成。dynamicRendering・synchronization2と、材質テクスチャ表の索引化に要る
//! ディスクリプタ索引の2機能と、テクスチャのブロック圧縮と立方体の配列画像を有効化する。

use ash::vk;

use crate::error::レンダラーError;
use crate::vulkan::gpuデバイス::GPUデバイス;
use crate::vulkan::実表示計測;
use crate::実表示時刻計測::実表示計測状況;

pub(in crate::vulkan) fn try_生成する(
    instance: &ash::Instance, 物理デバイス: vk::PhysicalDevice, キューファミリ添字: u32, 大点描画対応: bool, 実表示計測状況: 実表示計測状況
) -> Result<(GPUデバイス, vk::Queue), レンダラーError> {
    let キュー優先度 = [1.0_f32];
    let キュー生成情報 = [vk::DeviceQueueCreateInfo::default().queue_family_index(キューファミリ添字).queue_priorities(&キュー優先度)];

    // @explain @contract @external 実表示時刻の計測に使う2拡張は、対応している環境でのみ有効化する。
    // 注意: 機能構造体の連結も拡張を有効化したときだけ行う。非対応環境で連結するとデバイス生成が失敗する。
    let 提示待機を使うか = matches!(実表示計測状況, 実表示計測状況::計測できる);
    let mut 拡張一覧 = vec![ash::khr::swapchain::NAME.as_ptr()];
    if 提示待機を使うか {
        拡張一覧.extend(実表示計測::有効化する拡張名一覧.iter().map(|名前| 名前.as_ptr()));
    }
    let mut 提示id機能 = vk::PhysicalDevicePresentIdFeaturesKHR::default().present_id(true);
    let mut 提示待機機能 = vk::PhysicalDevicePresentWaitFeaturesKHR::default().present_wait(true);

    // @external @coupled shader_draw_parameters: SV_VertexIDの再現に使うSPIR-V DrawParameters機能に必要
    // （`physical_device::機能要件を満たすか`の選定基準と対にする）。
    let mut vulkan11機能 = vk::PhysicalDeviceVulkan11Features::default().shader_draw_parameters(true);
    // @purpose @coupled @see @rejected 材質テクスチャ表を非一様な添字で参照し、世代の常駐枚数に満たない残りの要素を未書き込みのまま束縛するために要る2機能。
    // 同じ2つを`physical_device`が選定の条件として掛けるため、ここで有効化に失敗する候補は選ばれていない
    // (参照: `crates/blitz_render/src/vulkan/ディスクリプタ索引機能.rs`)。
    // 注意: 表をシェーダーで要素数固定の配列として宣言するため`runtimeDescriptorArray`は要らない。要らない機能を
    // 必須にすると、固定長の表を読めるのに動かせない機材が出る。
    let mut vulkan12機能 = vk::PhysicalDeviceVulkan12Features::default().shader_sampled_image_array_non_uniform_indexing(true).descriptor_binding_partially_bound(true);
    let mut vulkan13機能 = vk::PhysicalDeviceVulkan13Features::default().dynamic_rendering(true).synchronization2(true);
    // @explain @contract @external @purpose @see @coupled 対応デバイスでのみ有効化する(粒子描画のPointSize指定、判断29)。未対応でも
    // 描画自体は続行できるため物理デバイス選定は左右しない(`大きな点描画に対応するか`)。
    //
    // texture_compression_bc: ブロック圧縮の画像形式を有効化せずにその形式の画像を作るのは仕様違反であるため、
    // 検査だけでなく有効化まで行う(参照: `_doc/設計/テクスチャのブロック圧縮と縮小段生成.md`「判断e」)。
    // image_cube_array: 点光源の影の立方体配列のビューを作るのに要る。同じく有効化まで行う
    // (参照: `_doc/設計/クラスタ多光源と点光源の影.md`「判断l」)。
    // 2つとも常にtrueで立てるのは、同じ機能を`physical_device`が選定の条件として掛けており、ここで有効化に失敗する候補が選ばれていないためである。
    let 基本機能 = vk::PhysicalDeviceFeatures::default().large_points(大点描画対応).texture_compression_bc(true).image_cube_array(true);

    let mut create_info = vk::DeviceCreateInfo::default()
        .queue_create_infos(&キュー生成情報)
        .enabled_extension_names(&拡張一覧)
        .enabled_features(&基本機能)
        .push_next(&mut vulkan11機能)
        .push_next(&mut vulkan12機能)
        .push_next(&mut vulkan13機能);
    if 提示待機を使うか {
        create_info = create_info.push_next(&mut 提示id機能).push_next(&mut 提示待機機能);
    }

    // @safety 安全性: instance・物理デバイスは選定済みで有効。create_infoは本関数内で
    // 構築した値のみを参照する。
    let device = unsafe { instance.create_device(物理デバイス, &create_info, None)? };
    // @safety 安全性: deviceは直前に生成済みで、キューファミリ添字は選定時に
    // グラフィックス対応が確認済みのインデックス。
    let queue = unsafe { device.get_device_queue(キューファミリ添字, 0) };
    // @safety 安全性: 物理デバイスは選定済みで、instanceの生存中に問い合わせる。
    let メモリ確保上限 = unsafe { instance.get_physical_device_properties(物理デバイス) }.limits.max_memory_allocation_count;

    Ok((GPUデバイス::new(device, メモリ確保上限), queue))
}
