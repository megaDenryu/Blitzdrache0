//! @explain @purpose 同じ型の画素段のSPIR-Vを、照明問い合わせ契約の名前を付けた組として運ぶ。
//! 組は静的値の名前とフィールドの名前を突き合わせて作り、位置の引数で並べないため、取り違えた組を作れない。

use blitz_shader_spirv::{布, 画素段のSPIRV};

// @explain 定数近似の契約と遠方環境の契約の画素段のSPIR-Vの組。
pub(crate) struct 契約ごとの画素段のSPIRV {
    定数近似の画素段: &'static 画素段のSPIRV,
    遠方環境の画素段: &'static 画素段のSPIRV,
}

impl 契約ごとの画素段のSPIRV {
    pub(crate) fn from布の描画の静的値() -> Self {
        Self {
            定数近似の画素段: &布::描画画素段SPIRV,
            遠方環境の画素段: &布::遠方環境の描画画素段SPIRV,
        }
    }

    pub(crate) fn 定数近似の画素段(&self) -> &'static 画素段のSPIRV {
        self.定数近似の画素段
    }

    pub(crate) fn 遠方環境の画素段(&self) -> &'static 画素段のSPIRV {
        self.遠方環境の画素段
    }
}
