//! @purpose @contract @explain 1つのフレームスロットが持つクラスタ格子の2本のバッファ。触れるのはセルごとの区間表と、その区間が指す
//! 局所光の添字列だけであり、誰が書いて誰が読むかを知らない。
//!
//! ホスト可視でなくデバイスローカルで確保するのは、この2本を書くのが選別のコンピュートだけであり、CPUが
//! 1バイトも書かないためである。書き込みの口を持たないことが、CPUから書ける余地を無くす。
//!
//! フレームスロットごとに持つのは、同じフレームの中で書いてから読む資源だからである。1本を全スロットで
//! 共有すると、次のフレームの選別が前のフレームの画素段が読んでいる最中の内容を上書きしうる。

use ash::vk;

use crate::error::レンダラーError;
use crate::vulkan::allocator::{GPU資源の確保係, 専用メモリ付きバッファ};
use crate::vulkan::gpuデバイス::GPUデバイス;
use crate::クラスタ多光源::{クラスタ光添字列の要素数, クラスタ格子の分割数};

/// @coupled @contract セル1つぶんの区間表のバイト数。`shaders/local_light_records.slang`の`ClusterCell`(開始位置と件数の2つ)と一致させる。
const セル1つのバイト数: usize = 8;
/// @explain クラスタ光添字列の1要素のバイト数。局所光レコード列への添字1つである。
const 添字1つのバイト数: usize = 4;

pub(super) struct クラスタ格子の資源 {
    格子: 専用メモリ付きバッファ,
    光添字列: 専用メモリ付きバッファ,
}

/// @coupled @explain 仮置きの分割数が決める格子の2本のバイト数。ヘッダへ書く分割数と同じ1箇所から読む。
pub(super) fn 格子と光添字列のバイト数() -> (u64, u64) {
    let 分割数 = クラスタ格子の分割数::仮置きの分割数を返す();
    let セルの総数 = usize::try_from(分割数.セルの総数()).unwrap_or_else(|_| panic!("セルの総数がusizeに収まらない"));
    let 格子 = u64::try_from(セルの総数 * セル1つのバイト数).unwrap_or_else(|_| panic!("クラスタ格子のバイト数がu64に収まらない"));
    let 光添字列 = u64::try_from(クラスタ光添字列の要素数(分割数) * 添字1つのバイト数).unwrap_or_else(|_| panic!("クラスタ光添字列のバイト数がu64に収まらない"));
    (格子, 光添字列)
}

impl クラスタ格子の資源 {
    /// @explain 2本を順に確保する。途中で失敗したら、そこまでに確保したぶんをその場で破棄する。
    pub(super) fn try_new(確保係: &GPU資源の確保係<'_>) -> Result<Self, レンダラーError> {
        let (格子のバイト数, 光添字列のバイト数) = 格子と光添字列のバイト数();
        // @purpose @external 転送元の用途を足すのは、検収の読み戻しがこの2本をホスト可視のバッファへコピーするためである。
        // 本番のフレーム経路はコピーを1度も積まないが、用途は確保のときにしか宣言できない。
        let 用途 = vk::BufferUsageFlags::STORAGE_BUFFER | vk::BufferUsageFlags::TRANSFER_SRC;
        let 格子 = 確保係.try_デバイスローカルバッファを確保する(格子のバイト数, 用途)?;
        match 確保係.try_デバイスローカルバッファを確保する(光添字列のバイト数, 用途) {
            Ok(光添字列) => Ok(Self { 格子, 光添字列 }),
            Err(エラー) => {
                格子.破棄する(確保係.論理デバイス());
                Err(エラー)
            }
        }
    }

    pub(super) fn 格子のバッファ(&self) -> vk::Buffer {
        self.格子.バッファのハンドル()
    }

    pub(super) fn 光添字列のバッファ(&self) -> vk::Buffer {
        self.光添字列.バッファのハンドル()
    }

    /// @contract 注意: 確保の逆順に破棄する。
    /// 前提: 破棄時点でGPU側の使用完了を呼び出し元が保証する。
    pub(super) fn 破棄する(&self, device: &GPUデバイス) {
        self.光添字列.破棄する(device);
        self.格子.破棄する(device);
    }
}
