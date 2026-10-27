//! 画面なしの起動: ウィンドウを作らず、同じ待機型のイベントループと同じ要求の受け手を利用者の出来事で動かし、ゲートウェイだけを起動する起動の指定と、その始め方。
//!
//! 待ち受けは「このPCだけ」に固定し、利用者ごとの設定を読みも書きもない。AI とテストの起動が、利用者の設定とファイアウォールの許可の画面に左右されないためである。ポート番号を渡せば固定、渡さなければランダムにする。
//! 待ち受けを始めたら、配信の URL を機械で読める1行で標準出力へ出す。標準入力が閉じたら終わる。保存していない変更は捨てる(保存は明示の操作である)。
//! 道具は、確認用の道具の2つ(確認用のメモと確認用の数の並び)と本物の道具(`本物の道具を足す工程`)を常に登録する。AI とテストが2つの型の道具をゲートウェイを通して確かめるためである。
//! 参照: `_doc/設計/エディターのWeb配信基盤.md`「判断10」、`_doc/設計/エディターのWeb配信基盤の第1段の実装の設計.md`「画面なしの起動(U3a)」、`_doc/設計/エディターのWeb配信基盤の第2段の実装の設計.md`「確認用の道具のクレート」。

#[path = "画面なしの起動def/標準入力の見張りdef.rs"]
mod 標準入力の見張りdef;

use std::iter::Peekable;

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_check_tools::確認用の道具を足す;
use blitz_editor_core::{ルートの生成Error, 絶対ディレクトリパス};
use blitz_editor_gateway::{Webの画面の置き場, ポートの方式, ポート番号, 待ち受けの設定, 待ち受け範囲};
use blitz_editor_web_core::{プロジェクト置き場, 道具の通信の変換の登録簿のビルダー};
use winit::event_loop::EventLoopProxy;

use crate::イベントループの受け手def::web配信def::Web配信;
use crate::エディターの利用者の出来事def::エディターの利用者の出来事;
use crate::エディターの起動エラーdef::エディターの起動Error;
use crate::本物の道具を足す工程::本物の道具を足す;
use crate::起動の指定def::起動の指定の読み込みError;

/// 標準出力へ出す、配信の URL の行の前置き。続けて配信の URL を書く。`cargo xtask editor-web-check` が同じ前置きでこの行を見つける。xtask が持つ同じ前置きとの一致は `cargo xtask conform` が確かめる。
const 配信のURLの行の前置き: &str = "[blitz_editor] 配信のURL ";

/// 画面なしの起動の指定とは、確認用の道具の編集ファイルを置くプロジェクト置き場と、ゲートウェイが待ち受けるポートの方式の組のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct 画面なしの起動の指定 {
    置き場: 絶対ディレクトリパス,
    ポートの方式: ポートの方式,
}

impl M不変Data for 画面なしの起動の指定 {}
impl MValueObject for 画面なしの起動の指定 {}

impl 画面なしの起動の指定 {
    /// 画面なしの語の後の引数を読む。置き場を1つ読み、続けて番号があれば固定の番号に、無ければランダムにする。余りは拒む。
    pub(crate) fn try_from語の後の引数(mut 引数: Peekable<impl Iterator<Item = String>>) -> Result<Self, 起動の指定の読み込みError> {
        let 置き場 = match 引数.next().map(絶対ディレクトリパス::try_from起動引数) {
            None | Some(Err(ルートの生成Error::空である)) => return Err(起動の指定の読み込みError::プロジェクト置き場が無い),
            Some(Err(理由)) => return Err(起動の指定の読み込みError::プロジェクト置き場を作れない(理由)),
            Some(Ok(置き場)) => 置き場,
        };
        let ポートの方式 = match 引数.next() {
            None => ポートの方式::ランダム,
            Some(語) => {
                let 番号 = 語.parse::<u16>().map_err(|_| 起動の指定の読み込みError::ポート番号を読めない(語.clone()))?;
                ポートの方式::固定(ポート番号::try_new(番号)?)
            }
        };
        match 引数.next() {
            Some(余り) => Err(起動の指定の読み込みError::知らない引数(余り)),
            None => Ok(Self { 置き場, ポートの方式 }),
        }
    }

    /// ゲートウェイが待ち受けるポートの方式。
    pub(crate) fn ポートの方式(&self) -> ポートの方式 {
        self.ポートの方式
    }

    /// 確認用の道具を登録した Web配信を作り、「このPCだけ」でゲートウェイを起動し、標準入力の見張りを始めて、配信の URL の行を標準出力へ出す。利用者ごとの設定は持たない。Web の画面の置き場は、ウィンドウのある起動と同じものを受ける。
    /// 見張りを始められなければ、Web配信を手放して(ゲートウェイが止まる)失敗を返す。
    pub(crate) fn try_始める(self, 出来事の送り手: EventLoopProxy<エディターの利用者の出来事>, 画面の置き場: Webの画面の置き場) -> Result<Web配信, エディターの起動Error> {
        let 設定 = 待ち受けの設定::new(待ち受け範囲::このPCだけ, self.ポートの方式());
        let 登録簿 = 本物の道具を足す(確認用の道具を足す(道具の通信の変換の登録簿のビルダー::default())).try_into登録簿()?;
        let mut web配信 = Web配信::new(登録簿, Some(プロジェクト置き場::new(self.置き場)), 出来事の送り手.clone(), None, 画面の置き場);
        let 配信のurl = web配信.try_ゲートウェイを起動する(設定)?;
        標準入力の見張りdef::標準入力が閉じたら終えるよう知らせる(出来事の送り手).map_err(エディターの起動Error::標準入力の見張りを始められなかった)?;
        println!("{配信のURLの行の前置き}{配信のurl}");
        Ok(web配信)
    }
}
