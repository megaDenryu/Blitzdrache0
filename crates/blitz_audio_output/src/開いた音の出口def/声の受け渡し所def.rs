//! @explain @rejected @contract @see 声の受け渡し所: 主スレッドと音を出すスレッドが共有する、最新の命令の1枠と、音を出すスレッドが手放した波形の番号の知らせ(判断7)。
//! 主スレッドは枠を lock で置き換え、音を出すスレッドは try_lock だけで取る。標準ライブラリの mpsc は、送る側の途中で読む側が回って待つことがあるので使わない。
//! 命令はどれも「この状態にせよ」なので、取られる前に置き換えた命令は、順に適用しても鳴らずに終わる命令である。最新の1枠だけでも最後の状態は同じになる。

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, PoisonError, TryLockError};

use super::声の命令の番号def::声の命令の番号;
use super::番号付きの声の命令def::番号付きの声の命令;

/// @explain 声の受け渡し所とは、音を出すスレッドがまだ取っていない最新の声の命令の1枠と、音を出すスレッドがもう持っていない命令の番号の下限を持つ、2つのスレッドの共有の場所のことである。
#[derive(Debug)]
pub(super) struct 声の受け渡し所 {
    次の命令: Mutex<Option<番号付きの声の命令>>,
    手放した番号の下限: AtomicU64, // 音を出すスレッドは、この番号より前の命令の波形をもう持っていない
}

impl 声の受け渡し所 {
    /// @explain 枠が空で、まだ何も手放していない受け渡し所を作る。
    pub(super) fn new() -> Self {
        Self {
            次の命令: Mutex::new(None),
            手放した番号の下限: AtomicU64::new(声の命令の番号::default().値()),
        }
    }

    /// @explain 主スレッドが呼ぶ。枠の命令をこの命令に置き換え、音を出すスレッドがまだ取っていなかった前の命令を返す。
    pub(super) fn set次の命令(&self, 命令: 番号付きの声の命令) -> Option<番号付きの声の命令> {
        self.次の命令.lock().unwrap_or_else(PoisonError::into_inner).replace(命令)
    }

    /// @explain @contract 音を出すスレッドが呼ぶ。枠に命令があれば取り、枠を空にする。主スレッドが置き換えている最中なら待たずに None を返し、次の呼び出しで取る。
    pub(super) fn take次の命令(&self) -> Option<番号付きの声の命令> {
        match self.次の命令.try_lock() {
            Ok(mut 枠) => 枠.take(),
            Err(TryLockError::Poisoned(毒された枠)) => 毒された枠.into_inner().take(),
            Err(TryLockError::WouldBlock) => None,
        }
    }

    /// @explain @contract 音を出すスレッドが呼ぶ。前の波形を手放した後に書く(Release)。
    pub(super) fn set手放した番号の下限(&self, 下限: 声の命令の番号) {
        self.手放した番号の下限.store(下限.値(), Ordering::Release);
    }

    /// @explain @contract 主スレッドが呼ぶ。読んだ番号より前の命令の波形は、音を出すスレッドがもう持っていない(Acquire)。
    pub(super) fn 手放した番号の下限(&self) -> 声の命令の番号 {
        声の命令の番号::from値(self.手放した番号の下限.load(Ordering::Acquire))
    }
}
