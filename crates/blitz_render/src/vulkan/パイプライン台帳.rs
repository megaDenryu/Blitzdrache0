//! 材質を読む描画族(シーン・シャドウ)のパイプライン状態オブジェクトの台帳。担当するのは、パイプラインキーから
//! VkPipelineへの唯一の対応と、族ごとのパイプラインレイアウトの所有である。
//!
//! 布・粒子・全画面・コンピュートはこの台帳の外にあり、それぞれの段階資源が自分のパイプラインを持ち続ける。
//! 材質を読まないパイプラインへ材質の軸を強制しないためである。
//! 深度プリパスは色パスと同じレイアウト・同じ`シェーダー一式`の頂点段から作るため、独立した族でなくこの台帳の3つ目の表として持つ。
//! キーの型は`key`、描画先の一意化は`render_target`、照明資源の束縛レイアウトは`lighting_binding_layout`、
//! 起動時に数え上げる必要キー集合は`required_keys`、台帳が持つ成分からのキーの組み立ては`key_build`、キーと実体の対応表は`entry_table`、実体の作り方は`device_supplier`、
//! レイアウトの所有は`layouts`にある。生成の局面は`create`、シェーダーの差し替えの取引は`reload`が持つ。
//! `シーンの描画先`と`シーンの照明束縛`は起動時に決めた契約であり、キーを組み立てるのは台帳自身である
//! (呼び出し元が成分を持ち回らない)。`深度プリパス方式`からは色パスの深度の扱いを導くため、台帳が唯一の持ち主である。
//! 参照: `_doc/設計/GPU資源束縛の分離と索引化.md`「段階導入」の段6

#[path = "パイプライン台帳/表の構築.rs"]
mod 表の構築;
#[path = "パイプライン台帳/create.rs"]
mod create;
#[path = "パイプライン台帳/デバイスパイプライン供給元.rs"]
mod デバイスパイプライン供給元;
#[path = "パイプライン台帳/パイプライン記載表def.rs"]
mod パイプライン記載表def;
#[path = "パイプライン台帳/key.rs"]
mod key;
#[path = "パイプライン台帳/キーの組み立て.rs"]
mod キーの組み立て;
#[path = "パイプライン台帳/layouts.rs"]
mod layouts;
#[path = "パイプライン台帳/照明束縛レイアウトdef.rs"]
mod 照明束縛レイアウトdef;
#[path = "パイプライン台帳/reload.rs"]
mod reload;
#[path = "パイプライン台帳/描画先の一意化def.rs"]
mod 描画先の一意化def;
#[path = "パイプライン台帳/必要なキー.rs"]
mod 必要なキー;
#[path = "パイプライン台帳/supplier.rs"]
mod supplier;
#[cfg(test)]
#[path = "パイプライン台帳/表tests.rs"]
mod 表tests;

use ash::vk;

use crate::error::レンダラーError;
use crate::フレーム構成def::深度プリパス方式;

use パイプライン記載表def::パイプライン記載表;

pub(crate) use key::パイプラインキー;
pub(crate) use 照明束縛レイアウトdef::照明束縛レイアウト;
pub(crate) use 描画先の一意化def::描画先の一意化;

pub(crate) struct 材質描画族パイプライン台帳 {
    レイアウト: layouts::材質描画族のレイアウト,
    シーンの描画先: 描画先の一意化,       // 起動時に決めた描画先の契約
    シーンの照明束縛: 照明束縛レイアウト, // 起動時に決めた照明の契約
    深度プリパス方式: 深度プリパス方式,   // 起動時の計測条件が選んだ深度プリパスの方式
    シャドウの描画先: 描画先の一意化,
    深度プリパスの描画先: 描画先の一意化,
    シーン: パイプライン記載表<vk::Pipeline>,
    シャドウ: パイプライン記載表<vk::Pipeline>,
    深度プリパス: パイプライン記載表<vk::Pipeline>,
}

impl 材質描画族パイプライン台帳 {
    /// 未知のキーは型付きの失敗である。記録の途中で作る選択肢を持たない。
    pub(crate) fn try_参照する(&self, キー: パイプラインキー) -> Result<vk::Pipeline, レンダラーError> {
        let 表 = match キー {
            パイプラインキー::シーン { .. } => &self.シーン,
            パイプラインキー::シャドウ { .. } => &self.シャドウ,
            パイプラインキー::深度プリパス { .. } => &self.深度プリパス,
        };
        表.try_参照する(キー).copied()
    }

    /// このレンダラーが積む深度プリパスの方式。フレームの組み立てが「プリパスを積むか」をこの1箇所から読む。
    pub(crate) const fn 深度プリパス方式(&self) -> 深度プリパス方式 {
        self.深度プリパス方式
    }

    pub(crate) const fn シーンlayout(&self) -> vk::PipelineLayout {
        self.レイアウト.シーン()
    }

    pub(crate) const fn シャドウlayout(&self) -> vk::PipelineLayout {
        self.レイアウト.シャドウ()
    }

    /// 前提: レンダラー全体の破棄順を持つ`renderer/destroy.rs`が、GPU待機の済んだ1段として呼ぶ。
    /// パイプラインを全部捨ててからレイアウトを捨てる。レイアウトを参照するパイプラインが残っていてはならないためである。
    pub(crate) fn 破棄する(&mut self, device: &ash::Device) {
        self.シーン.破棄する(|pipeline| デバイスパイプライン供給元::パイプラインを破棄する(device, pipeline));
        self.シャドウ.破棄する(|pipeline| デバイスパイプライン供給元::パイプラインを破棄する(device, pipeline));
        self.深度プリパス.破棄する(|pipeline| デバイスパイプライン供給元::パイプラインを破棄する(device, pipeline));
        self.レイアウト.破棄する(device);
    }
}
