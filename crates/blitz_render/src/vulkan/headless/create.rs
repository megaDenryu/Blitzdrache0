//! @explain @purpose @external @contract ウインドウなし実行GPU環境の生成局面。呼ばれるのは検査の組み立て時の1回だけである。
//!
//! インスタンスの生成と検証層の有効化は`validation`が担う。論理デバイスの拡張はスワップチェーンを
//! 要求しない。有効化するのは`synchronization2`だけであり、これはレンダーグラフのバリア発行が
//! `vkCmdPipelineBarrier2`を使うためである。

use ash::vk;

use super::validation;
use super::ウインドウなし実行GPU環境;
use crate::error::レンダラーError;
use crate::vulkan::gpuデバイス::GPUデバイス;
use crate::vulkan::未送信のコマンドバッファ数::未送信のコマンドバッファ数;
use crate::検証カウンタdef::検証カウンタ;

/// @explain @purpose インスタンスから作る論理デバイス側の組。生成の途中で失敗したときにインスタンスを別に片付けられるよう、
/// インスタンスとは別の組で返す。
struct デバイスの生成結果 {
    physical_device: vk::PhysicalDevice,
    メモリプロパティ: vk::PhysicalDeviceMemoryProperties, // 選んだ物理デバイスのメモリの性質。環境の寿命のあいだ変わらないので、ここで1回だけ読む
    device: GPUデバイス,
    queue: vk::Queue,
    キューファミリ添字: u32,
    command_pool: vk::CommandPool,
}

impl ウインドウなし実行GPU環境 {
    pub(crate) fn try_new() -> Result<Self, レンダラーError> {
        // @safety 安全性: このプロセスで他にVulkanローダーを読み込んでいないことは、検査が描画と同時に走らないことで保証する。
        let entry = unsafe { ash::Entry::load()? };
        let 検証カウンタ = 検証カウンタ::new();
        let 検証 = validation::検証つきインスタンス::try_new(&entry, &検証カウンタ)?;
        match デバイスの生成結果::try_fromインスタンス(&検証.instance) {
            Ok(生成結果) => Ok(Self {
                entry,
                検証,
                検証カウンタ,
                physical_device: 生成結果.physical_device,
                メモリプロパティ: 生成結果.メモリプロパティ,
                device: 生成結果.device,
                queue: 生成結果.queue,
                キューファミリ添字: 生成結果.キューファミリ添字,
                command_pool: 生成結果.command_pool,
                未送信のコマンドバッファ数: 未送信のコマンドバッファ数::default(),
            }),
            Err(エラー) => {
                検証.破棄する();
                Err(エラー)
            }
        }
    }
}

impl デバイスの生成結果 {
    fn try_fromインスタンス(instance: &ash::Instance) -> Result<Self, レンダラーError> {
        let (physical_device, キューファミリ添字) = super::select::try_物理デバイスとキューファミリを選定する(instance)?;
        // @safety 安全性: physical_deviceは選定済みで、instanceは呼び出し元が破棄せず有効に保っている。
        let メモリプロパティ = unsafe { instance.get_physical_device_memory_properties(physical_device) };
        let (device, queue) = try_論理デバイスを作る(instance, physical_device, キューファミリ添字)?;
        let プール生成情報 = vk::CommandPoolCreateInfo::default().flags(vk::CommandPoolCreateFlags::RESET_COMMAND_BUFFER).queue_family_index(キューファミリ添字);
        // @safety 安全性: deviceは直前に生成済みで、キューファミリ添字は選定済みの正当な値。
        let command_pool = match unsafe { device.create_command_pool(&プール生成情報, None) } {
            Ok(pool) => pool,
            Err(エラー) => {
                // @safety 安全性: deviceはこのスコープの唯一の所有者で、以降使用しない。
                unsafe { device.destroy_device(None) };
                return Err(エラー.into());
            }
        };
        Ok(Self {
            physical_device,
            メモリプロパティ,
            device,
            queue,
            キューファミリ添字,
            command_pool,
        })
    }
}

fn try_論理デバイスを作る(instance: &ash::Instance, physical_device: vk::PhysicalDevice, キューファミリ添字: u32) -> Result<(GPUデバイス, vk::Queue), レンダラーError> {
    let キュー優先度 = [1.0_f32];
    let キュー生成情報 = [vk::DeviceQueueCreateInfo::default().queue_family_index(キューファミリ添字).queue_priorities(&キュー優先度)];
    let mut vulkan13機能 = vk::PhysicalDeviceVulkan13Features::default().synchronization2(true);
    let create_info = vk::DeviceCreateInfo::default().queue_create_infos(&キュー生成情報).push_next(&mut vulkan13機能);
    // @safety 安全性: physical_deviceは選定済みで、生成情報はこのスコープの値だけを参照する。
    let device = unsafe { instance.create_device(physical_device, &create_info, None)? };
    // @safety 安全性: deviceは直前に生成済みで、キューファミリ添字は選定済み、添字0は必ず存在する。
    let queue = unsafe { device.get_device_queue(キューファミリ添字, 0) };
    // @safety 安全性: physical_deviceは選定済みで有効。
    let メモリ確保上限 = unsafe { instance.get_physical_device_properties(physical_device) }.limits.max_memory_allocation_count;
    Ok((GPUデバイス::new(device, メモリ確保上限), queue))
}
