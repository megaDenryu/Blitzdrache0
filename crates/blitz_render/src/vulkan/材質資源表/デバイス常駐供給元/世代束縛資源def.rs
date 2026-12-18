//! @explain @purpose @rejected @contract 資源表世代1つぶんの束縛先。担当するのは、その世代の材質レコードのストレージバッファと材質のセットを確保し、
//! 退役のときに1組として解放することである。
//!
//! ディスクリプタプールを世代ごとに1つ持つのは、世代の退役がプール1つの破棄で完結するためである。プールを世代で共有すると、
//! どのセットがどの世代のものかを別に管理し、退役の順番と解放の順番を合わせ続けることになる。
//! 注意: 表の要素数はレイアウトの容量ぶん確保する。実際に書き込むのはその世代の常駐枚数までであり、残りは部分束縛で残す。

use ash::vk;

use crate::error::レンダラーError;
use crate::vulkan::descriptor::材質の割り当て済みセット;
use crate::vulkan::gpuデバイス::GPUデバイス;
use crate::vulkan::material_record::材質レコードバッファ;
use crate::vulkan::材質資源表::generation_record::世代内材質レコード;
use crate::vulkan::材質資源表::世代の画像def::世代の画像;
use crate::vulkan::材質資源表::材質資源表def::材質資源の作業環境;

pub(in crate::vulkan::材質資源表) struct 世代束縛資源 {
    レコードバッファ: 材質レコードバッファ,
    pool: vk::DescriptorPool,
    材質のセット: 材質の割り当て済みセット,
}

impl 世代束縛資源 {
    pub(in crate::vulkan::材質資源表) fn try_new(環境: 材質資源の作業環境<'_>, 画像集合: &[世代の画像], レコード列: &[世代内材質レコード]) -> Result<Self, レンダラーError> {
        let レコードバッファ = 材質レコードバッファ::try_new(環境.転送係, レコード列)?;
        let pool = match try_プールを生成する(環境) {
            Ok(値) => 値,
            Err(エラー) => {
                レコードバッファ.破棄する(環境.論理デバイス());
                return Err(エラー);
            }
        };
        match try_セットを割り当てて結ぶ(環境, pool, &レコードバッファ, 画像集合) {
            Ok(材質のセット) => Ok(Self {
                レコードバッファ, pool, 材質のセット
            }),
            Err(エラー) => {
                // @safety 安全性: poolはこのスコープの唯一の所有者で、以降使用しない。
                unsafe { 環境.論理デバイス().destroy_descriptor_pool(pool, None) };
                レコードバッファ.破棄する(環境.論理デバイス());
                Err(エラー)
            }
        }
    }

    pub(in crate::vulkan::材質資源表) fn 材質のセット(&self) -> vk::DescriptorSet {
        self.材質のセット.セットのハンドル()
    }

    /// @contract @explain 注意: プールの破棄がセットの解放を暗黙に行う。
    /// 前提: この世代を束縛した全フレームのフェンス通過を呼び出し元が確認してから呼ぶ。
    pub(in crate::vulkan::材質資源表) fn 破棄する(&self, device: &GPUデバイス) {
        // @safety 安全性: poolはSelfが唯一の所有者であり、破棄時点でGPU側の使用完了を呼び出し元が保証する。
        unsafe { device.destroy_descriptor_pool(self.pool, None) };
        self.レコードバッファ.破棄する(device);
    }
}

fn try_プールを生成する(環境: 材質資源の作業環境<'_>) -> Result<vk::DescriptorPool, レンダラーError> {
    // @contract @explain 固定サンプラーのbindingも割り当ての対象であるため、書き込まなくてもプールに枠が要る。
    let プールサイズ一覧 = [
        vk::DescriptorPoolSize::default().ty(vk::DescriptorType::STORAGE_BUFFER).descriptor_count(1),
        vk::DescriptorPoolSize::default().ty(vk::DescriptorType::SAMPLED_IMAGE).descriptor_count(環境.セットレイアウト.材質テクスチャ表容量().枚数()),
        vk::DescriptorPoolSize::default().ty(vk::DescriptorType::SAMPLER).descriptor_count(1),
    ];
    let create_info = vk::DescriptorPoolCreateInfo::default().max_sets(1).pool_sizes(&プールサイズ一覧);
    // @safety 安全性: deviceは生成済みで有効。create_infoは本関数内で構築した値のみを参照する。
    Ok(unsafe { 環境.論理デバイス().create_descriptor_pool(&create_info, None)? })
}

fn try_セットを割り当てて結ぶ(
    環境: 材質資源の作業環境<'_>, pool: vk::DescriptorPool, レコードバッファ: &材質レコードバッファ, 画像集合: &[世代の画像]
) -> Result<材質の割り当て済みセット, レンダラーError> {
    let セット = 環境.セットレイアウト.try_材質のセットを1つ割り当てる(環境.論理デバイス(), pool)?;
    let ビューlist: Vec<vk::ImageView> = 画像集合.iter().map(世代の画像::ビュー).collect();
    セット.書き込み先(環境.論理デバイス()).世代の資源を結ぶ(レコードバッファ, &ビューlist);
    Ok(セット)
}
