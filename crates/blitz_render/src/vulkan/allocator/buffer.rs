//! @explain バッファの確保。担当する工程は「バッファを作り、要件に合う専用メモリを結び付け、途中で失敗したら
//! その場で作りかけを片付ける」ことであり、受け取るのはバイト数と用途、返すのは専用メモリ付きバッファである。

use ash::vk;

use super::メモリ区分::メモリ区分;
use super::{GPU資源の確保係, ホスト可視メモリへ書く断片, 専用メモリ付きバッファ};
use crate::error::レンダラーError;
use crate::gpuメモリ統計::GPUメモリ用途;

impl GPU資源の確保係<'_> {
    /// @explain GPUの中だけで読み書きするバッファを確保する。中身は呼び出し側が転送で書くまで未定義である。
    pub(crate) fn try_デバイスローカルバッファを確保する(&self, バイト数: u64, 用途: vk::BufferUsageFlags) -> Result<専用メモリ付きバッファ, レンダラーError> {
        self.try_バッファを作って専用メモリを結び付ける(バイト数, 用途, メモリ区分::デバイスローカル, GPUメモリ用途::デバイスバッファ)
    }

    /// @explain ホストから書けるバッファを確保し、渡したバイト列で初期化する。ステージングとシェーダー定数が使う。
    pub(crate) fn try_ホスト可視バッファを確保して書き込む(&self, データ: &[u8], 用途: vk::BufferUsageFlags) -> Result<専用メモリ付きバッファ, レンダラーError> {
        let 確保済み = self.try_書き込み用のホスト可視バッファを確保する(データ.len(), 用途)?;
        let 書いた結果 = 確保済み.try_ホスト可視メモリの中身を書き換える(self.device, データ);
        self.try_書き込み失敗時は破棄して返す(確保済み, 書いた結果)
    }

    /// @explain @purpose ホストから書けるバッファを`バイト数`で確保し、断片をそれぞれの開始位置へ書く。写像は1回だけ行う。断片が覆わない部分の中身は未定義である。
    /// 呼び出し元が区画ごとに持つ画素を、全体を1つの配列へ組まずにステージングへ並べるときに使う。
    pub(crate) fn try_ホスト可視バッファを確保して断片を書き込む<'a>(
        &self,
        バイト数: usize,
        断片list: impl Iterator<Item = ホスト可視メモリへ書く断片<'a>>,
        用途: vk::BufferUsageFlags,
    ) -> Result<専用メモリ付きバッファ, レンダラーError> {
        let 確保済み = self.try_書き込み用のホスト可視バッファを確保する(バイト数, 用途)?;
        let 書いた結果 = 確保済み.try_ホスト可視メモリへ断片を書き込む(self.device, バイト数, 断片list);
        self.try_書き込み失敗時は破棄して返す(確保済み, 書いた結果)
    }

    /// @explain ホストから書けるバッファを`バイト数`で確保し、写像した先の全体を`並べる`へ渡して埋めさせる。写像は1回だけ行う。
    /// 呼び出し側の値を中間のバイト列へ組まずに、確保したメモリへ直接並べるときに使う。`並べる`が書かなかった部分の中身は未定義である。
    pub(crate) fn try_ホスト可視バッファを確保して直接並べる(&self, バイト数: usize, 用途: vk::BufferUsageFlags, 並べる: impl FnOnce(&mut [u8])) -> Result<専用メモリ付きバッファ, レンダラーError> {
        let 確保済み = self.try_書き込み用のホスト可視バッファを確保する(バイト数, 用途)?;
        let 書いた結果 = 確保済み.try_ホスト可視メモリの先頭へ直接並べる(self.device, バイト数, 並べる);
        self.try_書き込み失敗時は破棄して返す(確保済み, 書いた結果)
    }

    /// @explain GPUが書いた結果をホストへ持ち帰るためのバッファを確保する。中身は転送で埋まるため初期化しない。
    pub(crate) fn try_読み戻し先のホスト可視バッファを確保する(&self, バイト数: u64, 用途: vk::BufferUsageFlags) -> Result<専用メモリ付きバッファ, レンダラーError> {
        self.try_バッファを作って専用メモリを結び付ける(バイト数, 用途, メモリ区分::ホスト可視, GPUメモリ用途::読み戻しバッファ)
    }

    // @explain ホスト可視バッファへ書き込む3つのメソッドが共有する確保。`バイト数`をu64へ直し、ホストから書くバッファとして確保する。
    fn try_書き込み用のホスト可視バッファを確保する(&self, バイト数: usize, 用途: vk::BufferUsageFlags) -> Result<専用メモリ付きバッファ, レンダラーError> {
        let 確保するバイト数 = u64::try_from(バイト数).unwrap_or_else(|_| panic!("バッファサイズがu64に収まらない"));
        self.try_バッファを作って専用メモリを結び付ける(確保するバイト数, 用途, メモリ区分::ホスト可視, GPUメモリ用途::ホストバッファ)
    }

    // @explain ホスト可視バッファへ書き込む3つのメソッドが共有する後処理。書き込みに失敗していれば確保したバッファを破棄してからエラーを返し、成功していればそのバッファを返す。
    fn try_書き込み失敗時は破棄して返す(&self, 確保済み: 専用メモリ付きバッファ, 書いた結果: Result<(), レンダラーError>) -> Result<専用メモリ付きバッファ, レンダラーError> {
        if let Err(エラー) = 書いた結果 {
            確保済み.破棄する(self.device);
            return Err(エラー);
        }
        Ok(確保済み)
    }

    fn try_バッファを作って専用メモリを結び付ける(
        &self, バイト数: u64, 用途: vk::BufferUsageFlags, 区分: メモリ区分, メモリ用途: GPUメモリ用途
    ) -> Result<専用メモリ付きバッファ, レンダラーError> {
        let create_info = vk::BufferCreateInfo::default().size(バイト数).usage(用途).sharing_mode(vk::SharingMode::EXCLUSIVE);
        // @safety 安全性: deviceは生成済みで有効。
        let buffer = unsafe { self.device.create_buffer(&create_info, None)? };
        // @safety 安全性: bufferは直前に生成済み。
        let 要件 = unsafe { self.device.get_buffer_memory_requirements(buffer) };
        let memory = match self.try_要件に合う専用メモリを確保する(要件, 区分, メモリ用途) {
            Ok(memory) => memory,
            Err(エラー) => {
                // @safety 安全性: bufferはこのスコープの唯一の所有者で、以降使用しない。
                unsafe { self.device.destroy_buffer(buffer, None) };
                return Err(エラー);
            }
        };
        // @safety 安全性: bufferとmemoryはともに直前に生成済みで、offsetは0(専用確保のため衝突しない)。
        if let Err(エラー) = unsafe { self.device.bind_buffer_memory(buffer, memory, 0) } {
            // @safety 安全性: bufferはこのスコープの唯一の所有者で、結び付けに失敗したためGPUは使用していない。
            unsafe { self.device.destroy_buffer(buffer, None) };
            self.device.メモリを解放する(memory);
            return Err(エラー.into());
        }
        Ok(専用メモリ付きバッファ::fromバッファとメモリと確保バイト数(buffer, memory, 要件.size))
    }
}
