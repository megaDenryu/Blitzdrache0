//! @explain @contract @see 開いた音の出口: Windows のビルドの音の世界の中身。音の出口のスレッドと、主スレッドから声の命令を送る側を持つ(判断2・判断7)。
//! 捨てるときは、先にスレッドとストリームを終え、その後に主スレッドが持つ波形の複製を捨てる。この順なら、標本の列の解放は鳴らしているコールバックの中で起きない。

#[path = "開いた音の出口def/cpalの出口.rs"]
mod cpalの出口;
#[path = "開いた音の出口def/声の受け渡し所def.rs"]
mod 声の受け渡し所def;
#[path = "開いた音の出口def/声の命令def.rs"]
mod 声の命令def;
#[path = "開いた音の出口def/声の命令の番号def.rs"]
mod 声の命令の番号def;
#[path = "開いた音の出口def/声を受け取る側def.rs"]
mod 声を受け取る側def;
#[path = "開いた音の出口def/声を送る側def.rs"]
mod 声を送る側def;
#[path = "開いた音の出口def/番号付きの声の命令def.rs"]
mod 番号付きの声の命令def;
#[path = "開いた音の出口def/音の出口のスレッドdef.rs"]
mod 音の出口のスレッドdef;

use std::sync::Arc;

use blitz_audio::音の波形;
use 声の受け渡し所def::声の受け渡し所;
use 声の命令def::声の命令;
use 声を送る側def::声を送る側;
use 音の出口のスレッドdef::音の出口のスレッド;

use crate::音の出口を開けないError;

/// @explain 開いた音の出口とは、既定の出力機器を開いて鳴らしている音の出口のスレッドと、そこへ声の命令を送る主スレッド側の組のことである。
#[derive(Debug)]
pub(crate) struct 開いた音の出口 {
    スレッド: 音の出口のスレッド,
    送る側: 声を送る側,
}

impl 開いた音の出口 {
    /// @explain 既定の出力機器を開いて鳴らし始める。
    pub(crate) fn try_開く() -> Result<Self, 音の出口を開けないError> {
        let 受け渡し所 = Arc::new(声の受け渡し所::new());
        let スレッド = 音の出口のスレッド::try_開く(Arc::clone(&受け渡し所))?;
        Ok(Self {
            スレッド, 送る側: 声を送る側::new(受け渡し所)
        })
    }

    /// @explain 鳴っている声を止め、この波形を頭から鳴らす。
    pub(crate) fn 声を鳴らす(&mut self, 波形: 音の波形) {
        self.送る側.命令を送る(声の命令::鳴らす(波形));
    }

    pub(crate) fn 声を止める(&mut self) {
        self.送る側.命令を送る(声の命令::止める);
    }
}

impl Drop for 開いた音の出口 {
    // @contract @explain 注意: フィールドの送る側(波形の複製)は、この後に捨てられる。先にスレッドを終えて、音を出すスレッドが持つ波形の参照を無くしておく。
    fn drop(&mut self) {
        self.スレッド.終わらせる();
    }
}
