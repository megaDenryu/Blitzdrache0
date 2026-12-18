//! @explain @contract @see Web画面: Web の画面のパネルの状態。層6から受けた表示(配信の動きと希望の設定)と、その配信の URL から作った QR コードのマス目と、書き換えている途中の設定の下書きと、層6へまだ渡していない操作を持つ。描画の状態なので設計解釈マーカーを付けない。
//!
//! 層4はゲートウェイと Web の契約の型を知らないため、URL の文・今効いている待ち受けの文・設定は層4の値(`Web画面の表示`・`Web配信の設定`)で受ける。層6が表示を渡し(`Web画面::表示を受ける`)、描画の後に操作を受け取る(`Web画面::take操作list`)。
//! 下書きは、自分が作られた元の設定が、層6の希望の設定と違うときだけ、希望の設定から作り直す。利用者が書き換えている途中に、同じ設定の表示が届き直しても下書きを消さないためである。
//! 「設定を当てる」を押したら、下書きを破棄する。層6が設定を当てられないなどで希望の設定が変わらなくても、次の表示で下書きが今効いている設定へ戻る。
//! 利用者がパネルで選べるのは待ち受け範囲だけである。ポート番号は層6がプロジェクトの識別子から決めるため、パネルは持たない。
//! パネルは初めて起動したときの並べ方には入れず、利用者がメニューの「表示」の「パネル」から開いたときだけ出す。
//! 参照: `_doc/設計/エディターのWeb配信基盤.md`「判断5」、`_doc/設計/エディターのWeb配信基盤の第1段の実装の設計.md`「単位の分け方」の U4。

#[path = "web画面def/qrのマス目def.rs"]
mod qrのマス目def;
#[path = "web画面def/web画面の木def.rs"]
mod web画面の木def;
#[path = "web画面def/web画面の表示def.rs"]
mod web画面の表示def;
#[path = "web画面def/web設定の下書きdef.rs"]
mod web設定の下書きdef;
#[path = "web画面def/web配信の操作def.rs"]
mod web配信の操作def;
#[path = "web画面def/web配信の設定def.rs"]
mod web配信の設定def;

use std::rc::Rc;

use qrのマス目def::{QRのマス目, QRのマス目の生成Error};
use web設定の下書きdef::Web設定の下書き;

pub use web画面の表示def::{Web画面の表示, Web配信の状態, Web配信中の情報};
pub use web配信の操作def::{Web画面の変更, Web配信の操作};
pub use web配信の設定def::{Web配信の待ち受け範囲, Web配信の設定};

/// @explain Web画面とは、層6から受けた表示と、その URL から作った QR コードのマス目と、書き換えている途中の設定の下書きと、層6へまだ渡していない操作の組のことである。
pub struct Web画面 {
    表示: Option<Web画面の表示>,                               // 層6がまだ渡していなければ None
    qr: Option<Result<Rc<QRのマス目>, QRのマス目の生成Error>>, // ゲートウェイが動いていなければ None。描画のたびに複製しないよう共有する
    下書き: Option<Web設定の下書き>,                           // 設定を変えられない起動では None。「設定を当てる」を押した後は、次の表示まで None
    web配信の操作list: Vec<Web配信の操作>,                     // 描画の後に層6へ渡す
}

impl Web画面 {
    /// @explain 表示をまだ受けていない、渡す操作の無い Web の画面。
    pub(crate) fn empty() -> Self {
        Self {
            表示: None,
            qr: None,
            下書き: None,
            web配信の操作list: Vec::new(),
        }
    }

    /// @explain 層6が渡した表示を受ける。下書きの元の設定が希望の設定と違えば、下書きを希望の設定から作り直す。表示が前と同じなら、ほかは何も変えない。配信の URL が替われば QR コードを作り直す。
    pub fn 表示を受ける(&mut self, 新しい表示: &Web画面の表示) {
        if self.下書き.as_ref().map(Web設定の下書き::元の設定) != 新しい表示.希望の設定() {
            self.下書き = 新しい表示.希望の設定().map(Web設定の下書き::from設定);
        }
        if self.表示.as_ref() == Some(新しい表示) {
            return;
        }
        self.qr = match 新しい表示.動き() {
            Web配信の状態::動いている(情報) => Some(QRのマス目::try_from文(情報.配信のurlの文()).inspect_err(|理由| log::warn!("[blitz_editor] QR コードを作れなかった: {理由}")).map(Rc::new)),
            Web配信の状態::動いていない(_) => None,
        };
        self.表示 = Some(新しい表示.clone());
    }

    /// @explain 部品が通知した変更を適用する。下書きを持たない起動では、設定の変更は何もしない。
    pub(crate) fn apply変更(&mut self, 変更: Web画面の変更) {
        match 変更 {
            Web画面の変更::待ち受け範囲を選んだ(範囲) => {
                if let Some(下書き) = &mut self.下書き {
                    下書き.範囲を選ぶ(範囲);
                }
            }
            Web画面の変更::ブラウザで開くを押した => self.web配信の操作list.push(Web配信の操作::ブラウザで開く),
            Web画面の変更::設定を当てるを押した => {
                let 操作 = self.設定を当てる操作を作る();
                self.web配信の操作list.extend(操作);
            }
            Web画面の変更::QRの欄が知らせた => {}
        }
    }

    /// @explain 層6へまだ渡していない操作を、求めた順に渡す。渡した操作は残さない。
    pub fn take操作list(&mut self) -> Vec<Web配信の操作> {
        std::mem::take(&mut self.web配信の操作list)
    }

    // @explain 下書きから設定を当てる操作を作り、下書きを破棄する。下書きを持たない起動では None を返す。
    fn 設定を当てる操作を作る(&mut self) -> Option<Web配信の操作> {
        let 設定 = self.下書き.as_ref()?.to設定();
        self.下書き = None;
        Some(Web配信の操作::設定を当てる(設定))
    }
}
