//! Web画面: Web の画面のパネルの状態。層6から受けた表示(配信の動きと希望の設定)と、その配信の URL から作った QR コードの升目と、書き換えている途中の設定の下書きと、層6へまだ渡していない求めを持つ。描画の状態なので設計解釈マーカーを付けない。
//!
//! 層4はゲートウェイと Web の契約の型を知らないため、URL の文・今効いている待ち受けの文・設定は層4の値(`Web画面の表示`・`Web配信の設定`)で受ける。層6が表示を渡し(`エディターの画面::web画面の表示を受ける`)、描画の後に求めを受け取る(`web配信の操作を渡す`)。
//! 下書きは、希望の設定が前に受けた表示と違うときだけ、その設定から作り直す。利用者が書き換えている途中に、同じ設定の表示が届き直しても下書きを消さないためである。
//! パネルは初めて起動したときの並べ方には入れず、利用者がメニューの「表示」の「パネル」から開いたときだけ出す。
//! 参照: `_doc/設計/エディターのWeb配信基盤.md`「判断5」、`_doc/設計/エディターのWeb配信基盤の第1段の実装の設計.md`「単位の分け方」の U4。

#[path = "web画面def/qrの升目def.rs"]
mod qrの升目def;
#[path = "web画面def/web画面の木def.rs"]
mod web画面の木def;
#[path = "web画面def/web画面の表示def.rs"]
mod web画面の表示def;
#[path = "web画面def/web設定の下書きdef.rs"]
mod web設定の下書きdef;
#[path = "web画面def/web配信のポートdef.rs"]
mod web配信のポートdef;
#[path = "web画面def/web配信の操作def.rs"]
mod web配信の操作def;
#[path = "web画面def/web配信の設定def.rs"]
mod web配信の設定def;

use blitz_editor_core::絶対ディレクトリパス;
use qrの升目def::{QRの升目, QRの升目の生成Error};
use web設定の下書きdef::Web設定の下書き;

pub use web画面の表示def::{Web画面の表示, Web配信が動いている様子, Web配信の動き};
pub use web配信のポートdef::{Web配信のポートの方式, Web配信のポートの方式の種類, Web配信のポート番号, Web配信のポート番号の生成Error};
pub use web配信の操作def::{Web画面の変更, Web配信の操作};
pub use web配信の設定def::{Web配信の待ち受け範囲, Web配信の設定};

/// Web画面とは、層6から受けた表示と、その URL から作った QR コードの升目と、書き換えている途中の設定の下書きと、層6へまだ渡していない求めの組のことである。
pub(crate) struct Web画面 {
    表示: Option<Web画面の表示>,                       // 層6がまだ渡していなければ無い
    qr: Option<Result<QRの升目, QRの升目の生成Error>>, // ゲートウェイが動いていなければ無い
    下書き: Option<Web設定の下書き>,                   // 設定を変えられない起動では無い
    求め: Vec<Web配信の操作>,
}

impl Web画面 {
    /// 表示をまだ受けていない、求めの無い Web の画面。
    pub(crate) fn empty() -> Self {
        Self {
            表示: None,
            qr: None,
            下書き: None,
            求め: Vec::new(),
        }
    }

    /// 層6が渡した表示を受ける。同じ表示なら何も変えない。希望の設定が前の表示と違えば、下書きをその設定から作り直し、配信の URL が替われば QR コードを作り直す。
    pub(crate) fn 表示を受ける(&mut self, 新しい表示: Web画面の表示) {
        if self.表示.as_ref() == Some(&新しい表示) {
            return;
        }
        if self.表示.as_ref().and_then(Web画面の表示::希望の設定) != 新しい表示.希望の設定() {
            self.下書き = 新しい表示.希望の設定().map(Web設定の下書き::from設定);
        }
        self.qr = match 新しい表示.動き() {
            Web配信の動き::動いている(様子) => Some(QRの升目::try_from文(様子.配信のurlの文())),
            Web配信の動き::動いていない(_) => None,
        };
        self.表示 = Some(新しい表示);
    }

    /// 部品が発した変更を当てる。下書きを持たない起動では、設定の変更は何もしない。
    pub(crate) fn 変更を当てる(&mut self, 変更: Web画面の変更) {
        match 変更 {
            Web画面の変更::待ち受け範囲を選んだ(範囲) => {
                if let Some(下書き) = &mut self.下書き {
                    下書き.範囲を選ぶ(範囲);
                }
            }
            Web画面の変更::ポートの方式を選んだ(種類) => {
                if let Some(下書き) = &mut self.下書き {
                    下書き.方式の種類を選ぶ(種類);
                }
            }
            Web画面の変更::ポート番号を入力した(入力) => {
                if let Some(下書き) = &mut self.下書き {
                    下書き.番号を入力する(入力);
                }
            }
            Web画面の変更::置き場を選ぶを押した => self.求め.push(Web配信の操作::置き場を選ぶ),
            Web画面の変更::ブラウザで開くを押した => self.求め.push(Web配信の操作::ブラウザで開く),
            Web画面の変更::設定を当てるを押した => {
                let 求め = self
                    .下書き
                    .as_ref()
                    .map(|下書き| 下書き.try_to設定().map_or_else(|誤り| Web配信の操作::設定を当てられない(誤り.to_string()), Web配信の操作::設定を当てる));
                self.求め.extend(求め);
            }
            Web画面の変更::QRの欄が知らせた => {}
        }
    }

    /// 利用者が選んだプロジェクト置き場を、設定の下書きへ書く。下書きを持たない起動では何もしない。
    pub(crate) fn 置き場を決める(&mut self, 置き場: 絶対ディレクトリパス) {
        if let Some(下書き) = &mut self.下書き {
            下書き.置き場を決める(置き場);
        }
    }

    /// 層6へまだ渡していない求めを、求めた順に渡す。渡した求めは残さない。
    pub(crate) fn 求めを渡す(&mut self) -> Vec<Web配信の操作> {
        std::mem::take(&mut self.求め)
    }
}
