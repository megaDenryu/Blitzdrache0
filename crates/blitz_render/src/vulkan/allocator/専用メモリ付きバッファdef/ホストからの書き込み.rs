//! @explain @contract @purpose ホストからこのバッファのメモリへ書き込む操作。担当するのは写像・書き込み・写像の解放という一連の手順であり、
//! いつ呼んでよいかの同期は呼び出し元が持つ。
//!
//! 書き込みは`allocator`の外から呼べない。外から書くのは、GPUが読んでいないことを示す値を受ける書き込み用の型(`フレームスロットごとのバッファ`・`容量を広げるフレームスロットごとのバッファ`・`ウインドウなしの環境で書き換えるホスト可視バッファ`)だけであり、どの型を使うかで、スロットで多重化しているか送信のたびに待つ環境で使うかが決まる。
//!
//! 前提: このバッファはホスト可視かつコヒーレントなメモリで確保されている。
//! 注意: 書き込み中のメモリをGPUが読んでいると内容が壊れる。この型の中で呼ぶのは、確保した直後の初期化と、書き込み用の型が受けた値で同期を確かめた後だけである。

use ash::vk;

use super::専用メモリ付きバッファ;
use crate::error::レンダラーError;
use crate::vertex::頂点;
use crate::vulkan::allocator::ホスト可視メモリへ書く断片;
use crate::vulkan::geometry::bytes;

/// @coupled 32ビット符号なし整数1つのバイト長。シェーダー側の`uint`1要素と一致する。
const 整数1つのバイト長: usize = 4;

impl 専用メモリ付きバッファ {
    /// @explain 先頭からデータ長ぶんを置き換える。データ長が確保量を超えていればこの型が止める。
    pub(in crate::vulkan::allocator) fn try_ホスト可視メモリの中身を書き換える(&self, device: &ash::Device, データ: &[u8]) -> Result<(), レンダラーError> {
        self.try_写像した先へ書き込む(device, データ.len(), |書込先| 書込先.copy_from_slice(データ))
    }

    /// @explain 先頭から数えた位置へデータ長ぶんを置き換える。列の1要素だけを差し替えるときに使う。
    /// 開始位置とデータ長の和が確保量を超えていればこの型が止める。
    pub(in crate::vulkan::allocator) fn try_ホスト可視メモリの一部を書き換える(&self, device: &ash::Device, 開始位置: usize, データ: &[u8]) -> Result<(), レンダラーError> {
        self.try_写像した先へ書き込む(device, 開始位置 + データ.len(), |書込先| 書込先[開始位置..].copy_from_slice(データ))
    }

    /// @explain 断片をそれぞれの開始位置へ書く。写像は1回だけ行う。`書き込む長さ`は断片が触れる範囲の終わりであり、確保量を超えていればこの型が止める。
    pub(in crate::vulkan::allocator) fn try_ホスト可視メモリへ断片を書き込む<'a>(
        &self, device: &ash::Device, 書き込む長さ: usize, 断片list: impl Iterator<Item = ホスト可視メモリへ書く断片<'a>>
    ) -> Result<(), レンダラーError> {
        self.try_写像した先へ書き込む(device, 書き込む長さ, |書込先| 断片をそれぞれの開始位置へ置く(書込先, 断片list))
    }

    /// @explain @purpose 先頭から32ビット符号なし整数の列をリトルエンディアンで書き込む。
    /// 中間のバイト列を組まずに書くのは、これが毎フレームの経路であり、フレームごとの確保を持ち込まないためである。
    /// 値の数の4倍が確保量を超えていればこの型が止める。
    pub(in crate::vulkan::allocator) fn try_ホスト可視メモリの先頭へ32ビット整数列を書き込む(&self, device: &ash::Device, 値一覧: &[u32]) -> Result<(), レンダラーError> {
        self.try_写像した先へ書き込む(device, 値一覧.len() * 整数1つのバイト長, |書込先| {
            整数列をリトルエンディアンで並べる(書込先, 値一覧);
        })
    }

    /// @explain 行列などの固定長の32ビット実数列を、中間のバイト列を作らずに書き込む。
    pub(in crate::vulkan::allocator) fn try_ホスト可視メモリの先頭へ32ビット実数列を書き込む<const 成分数: usize>(&self, device: &ash::Device, 値一覧: &[[f32; 成分数]]) -> Result<(), レンダラーError> {
        self.try_写像した先へ書き込む(device, 値一覧.len() * 成分数 * size_of::<f32>(), |書込先| 実数列をリトルエンディアンで並べる(書込先, 値一覧))
    }

    /// @explain 先頭から頂点の列を、頂点バッファの列のまま中間のバイト列を作らずに書き込む。毎フレーム頂点を書き換える描画対象が使う。
    pub(in crate::vulkan::allocator) fn try_ホスト可視メモリの先頭へ頂点列を書き込む(&self, device: &ash::Device, 頂点一覧: &[頂点]) -> Result<(), レンダラーError> {
        self.try_写像した先へ書き込む(device, 頂点一覧.len() * bytes::頂点バイト長, |書込先| bytes::頂点をバイト列へ並べる(書込先, 頂点一覧))
    }

    /// @explain 先頭から`書き込む長さ`の書込先を`並べる`へ渡し、呼び出し側の値を中間のバイト列を作らずに直接並べさせる。書き込む長さが確保量を超えていればこの型が止める。
    pub(in crate::vulkan::allocator) fn try_ホスト可視メモリの先頭へ直接並べる(&self, device: &ash::Device, 書き込む長さ: usize, 並べる: impl FnOnce(&mut [u8])) -> Result<(), レンダラーError> {
        self.try_写像した先へ書き込む(device, 書き込む長さ, 並べる)
    }

    /// @explain @purpose @contract 写像している間だけ有効な書込先を作り、書き終えたら写像を解く。
    /// 写像の有効な区間を決めるのはこの手順であるため、何を書くかだけを呼び出し側から受け取る。
    ///
    /// 注意: `書く`の中でpanicするとこの手順の写像の解放へ到達せず、そのメモリは写像されたまま残る。
    /// ここで受け取るのは同じ長さのバイト列を埋めるだけのクロージャであり、panicするのは長さの計算が壊れているとき、
    /// つまりプログラムのバグのときだけである。その場合は描画ループごと畳んで終えるため、後始末で写像を解く経路は置かない。
    fn try_写像した先へ書き込む(&self, device: &ash::Device, 書き込む長さ: usize, 書く: impl FnOnce(&mut [u8])) -> Result<(), レンダラーError> {
        self.写像で触る長さが確保量に収まることを確かめる(書き込む長さ);
        // @safety 安全性: memoryはHOST_VISIBLE|HOST_COHERENTで確保済み。WHOLE_SIZEでの写像は確保量全体を対象にする。
        let ポインタ = unsafe { device.map_memory(self.memory, 0, vk::WHOLE_SIZE, vk::MemoryMapFlags::empty())? };
        // @safety 安全性: ポインタは写像が返した確保量全体の先頭であり、書き込む長さが確保量以下であることを呼び出し元が保証する。
        let 書込先 = unsafe { std::slice::from_raw_parts_mut(ポインタ.cast::<u8>(), 書き込む長さ) };
        書く(書込先);
        // @safety 安全性: memoryはこの直前に写像済みの同一ハンドルである。
        unsafe { device.unmap_memory(self.memory) };
        Ok(())
    }
}

// @contract @explain 断片が書き込み先の外へ出るのは、呼び出し元の長さの計算が壊れているときだけであり、スライスの範囲の外として止まる。
fn 断片をそれぞれの開始位置へ置く<'a>(書込先: &mut [u8], 断片list: impl Iterator<Item = ホスト可視メモリへ書く断片<'a>>) {
    for 断片 in 断片list {
        let 終わり = 断片.開始位置() + 断片.バイト列().len();
        書込先[断片.開始位置()..終わり].copy_from_slice(断片.バイト列());
    }
}

fn 整数列をリトルエンディアンで並べる(書込先: &mut [u8], 値一覧: &[u32]) {
    for (区画, 値) in 書込先.chunks_exact_mut(整数1つのバイト長).zip(値一覧) {
        区画.copy_from_slice(&値.to_le_bytes());
    }
}

fn 実数列をリトルエンディアンで並べる<const 成分数: usize>(書込先: &mut [u8], 値一覧: &[[f32; 成分数]]) {
    for (区画, 値) in 書込先.chunks_exact_mut(size_of::<f32>()).zip(値一覧.iter().flatten()) {
        区画.copy_from_slice(&値.to_le_bytes());
    }
}
