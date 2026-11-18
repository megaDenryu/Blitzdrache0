//! エンジンが宣言し、レンダラーが実行する1フレームの組み立て方。処理位置の列と深度プリパスの方式の2つを持つ。
//! 処理位置の語彙は`stage`、深度プリパスの方式は`depth_prepass`、処理位置の列の妥当性の検査は`validation`にある。

use thiserror::Error;

use crate::error::フレーム入力不一致Error;
use crate::vulkan::readback::読み戻し対象;

#[path = "フレーム構成def/depth_prepass.rs"]
mod depth_prepass;
#[path = "フレーム構成def/stage.rs"]
mod stage;
#[path = "フレーム構成def/validation.rs"]
mod validation;

pub use depth_prepass::深度プリパス方式;
pub use stage::フレームの処理位置;
use validation::checkフレームの処理位置の列;

const フレームの処理位置の数の上限: usize = 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct フレーム構成 {
    処理位置の一覧: [Option<フレームの処理位置>; フレームの処理位置の数の上限],
    深度プリパス方式: 深度プリパス方式,
}

impl フレーム構成 {
    pub fn try_new(処理位置の一覧: &[フレームの処理位置]) -> Result<Self, フレーム構成の生成Error> {
        checkフレームの処理位置の列(処理位置の一覧)?;
        let mut 格納先 = [None; フレームの処理位置の数の上限];
        for (添字, 処理位置) in 処理位置の一覧.iter().copied().enumerate() {
            格納先[添字] = Some(処理位置);
        }
        Ok(Self {
            処理位置の一覧: 格納先,
            深度プリパス方式: 深度プリパス方式::使い色は近いか同値で比べる,
        })
    }

    /// 深度プリパスの方式を書き換えた構成を返す。生成の既定が`使い色は近いか同値で比べる`であるのは、2026-08-08の
    /// オーナー裁定がこの方式を全世界の既定に定めたためである(参照: `_doc/設計/放射輝度問い合わせ階層.md`「既定をBへ切り替えた再裁定」)。
    #[must_use]
    pub const fn with深度プリパス方式(self, 方式: 深度プリパス方式) -> Self {
        Self {
            処理位置の一覧: self.処理位置の一覧,
            深度プリパス方式: 方式,
        }
    }

    pub const fn 深度プリパス方式(&self) -> 深度プリパス方式 {
        self.深度プリパス方式
    }

    pub fn 処理位置の一覧(&self) -> impl Iterator<Item = フレームの処理位置> + '_ {
        self.処理位置の一覧.iter().flatten().copied()
    }

    pub fn 含むか(&self, 対象: フレームの処理位置) -> bool {
        self.処理位置の一覧().any(|処理位置| 処理位置 == 対象)
    }

    /// UIの処理位置を持たない構成はUIのパスを積まない。呼び出し側はこれが偽ならUIの入力を組まない。組むと、待っているUIテクスチャの部分の書き換えを写したまま積まずに失う。
    pub(crate) fn uiのパスを積むか(&self) -> bool {
        self.含むか(フレームの処理位置::UI)
    }

    /// 読み戻し対象を作る処理位置をこの構成が持つかを確かめる。ポスト処理が無い構成ではシーンが直接スワップチェーンへ描くため、圧縮前のHDR中間画像そのものが存在しない。
    pub(crate) fn check読み戻し対象の処理位置(&self, 対象: 読み戻し対象) -> Result<(), フレーム入力不一致Error> {
        if !self.含むか(フレームの処理位置::読み戻し) {
            return Err(フレーム入力不一致Error::読み戻しの処理位置なし);
        }
        if 対象 == 読み戻し対象::圧縮前のHDR && !self.含むか(フレームの処理位置::光のにじみと明るさの圧縮) {
            return Err(フレーム入力不一致Error::圧縮前のHDRの読み戻しにポスト処理が要る);
        }
        Ok(())
    }

    /// 処理位置を順位どおりの場所へ足した構成を返す。既に持っていればそのまま返す。深度プリパスの方式は変えない。
    /// 起動時に1度だけ呼ぶ(`レンダラーの作り方`が、重ね描きを使うと指定されたときに重ね描きの処理位置を足す)。足す処理位置は重ね描きだけであるため、feature `重ね描き` を有効にした構成にだけある。
    #[cfg(feature = "重ね描き")]
    pub(crate) fn 処理位置を足した値(self, 足す処理位置: フレームの処理位置) -> Self {
        if self.含むか(足す処理位置) {
            return self;
        }
        let mut 処理位置の列: Vec<フレームの処理位置> = self.処理位置の一覧().chain([足す処理位置]).collect();
        処理位置の列.sort_by_key(|処理位置| 処理位置.順位());
        let 足した = Self::try_new(&処理位置の列).unwrap_or_else(|誤り| panic!("検証を通った構成へ処理位置を順位どおりに足した列が検証に落ちた: {誤り}"));
        足した.with深度プリパス方式(self.深度プリパス方式)
    }
}

#[derive(Debug, Clone, Copy, Error, PartialEq, Eq)]
pub enum フレーム構成の生成Error {
    #[error("フレーム構成は処理位置を1つ以上持たなければならない")]
    空,
    #[error("フレーム構成が持てる処理位置は10以下である")]
    処理位置の数の超過,
    #[error("フレームの処理位置が重複しているか依存順序に反している")]
    重複または順序不正,
    #[error("現在のシーン描画には影の処理位置が必要である")]
    影なし,
    #[error("フレーム構成にはシーンの処理位置が必要である")]
    シーンなし,
}
