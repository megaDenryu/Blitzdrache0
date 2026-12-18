//! @explain @purpose 同じ型の画素段のSPIR-Vを、照明問い合わせ契約と材質変種の名前を付けた組として運ぶ。
//! 組は静的値の名前とフィールドの名前を突き合わせて作り、位置の引数で並べないため、取り違えた組を作れない。

use blitz_shader_spirv::{シーン描画, 画素段のSPIRV};

// @explain @coupled 照明問い合わせ契約と材質変種の組ごとの画素段のSPIR-V。フィールド名はblitz_renderの`契約と材質変種ごとの画素段`に揃える。
pub(crate) struct 契約と材質変種ごとの画素段のSPIRV {
    定数近似の標準金属粗さpbr: &'static 画素段のSPIRV,
    定数近似の地表の層の重ね合わせ: &'static 画素段のSPIRV,
    遠方環境の標準金属粗さpbr: &'static 画素段のSPIRV,
    遠方環境の地表の層の重ね合わせ: &'static 画素段のSPIRV,
}

impl 契約と材質変種ごとの画素段のSPIRV {
    pub(crate) fn fromシーン描画の静的値() -> Self {
        Self {
            定数近似の標準金属粗さpbr: &シーン描画::画素段SPIRV,
            定数近似の地表の層の重ね合わせ: &シーン描画::地表の層の画素段SPIRV,
            遠方環境の標準金属粗さpbr: &シーン描画::遠方環境の画素段SPIRV,
            遠方環境の地表の層の重ね合わせ: &シーン描画::地表の層の遠方環境の画素段SPIRV,
        }
    }

    pub(crate) fn 定数近似の標準金属粗さpbr(&self) -> &'static 画素段のSPIRV {
        self.定数近似の標準金属粗さpbr
    }

    pub(crate) fn 定数近似の地表の層の重ね合わせ(&self) -> &'static 画素段のSPIRV {
        self.定数近似の地表の層の重ね合わせ
    }

    pub(crate) fn 遠方環境の標準金属粗さpbr(&self) -> &'static 画素段のSPIRV {
        self.遠方環境の標準金属粗さpbr
    }

    pub(crate) fn 遠方環境の地表の層の重ね合わせ(&self) -> &'static 画素段のSPIRV {
        self.遠方環境の地表の層の重ね合わせ
    }
}
