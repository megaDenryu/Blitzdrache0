//! 連絡先のファイル: エディターの連絡先とランチャーの連絡先が共有する、連絡先のファイルの読み書きと、待って読む方針と、自分の書いたものだけを消す持ち主。
//! 連絡先の中身(識別子の有無・保存の形・宛先の作り方)は、使う側(エディターの連絡先・ランチャーの連絡先)が持つ。ここが持つのは、ファイルの場所と、その保存の形が読み書きする保存の形のバージョンを使った、ファイルの読む・待って読む・書く・消すである。
//! 連絡先のファイルは、ロックのファイルとは別のファイルである。排他のロックを掛けたファイルの全範囲を、Windows では、ほかのプロセスが読めないためである。
//! 連絡先が正しいかはロックで決まるため、異常終了で残った連絡先のファイルは害が無い。普通に終わるときは、書いた連絡先のファイルの値が消えるときにファイルも消す。
//! 参照: `_doc/設計/起動と複数プロジェクトの実装の設計.md`「判断2」「判断3」。

#[path = "連絡先のファイルdef/プロセスの番号def.rs"]
mod プロセスの番号def;
#[path = "連絡先のファイルdef/プロセスの番号の欄def.rs"]
mod プロセスの番号の欄def;
#[path = "連絡先のファイルdef/書いた連絡先のファイルdef.rs"]
mod 書いた連絡先のファイルdef;
#[path = "連絡先のファイルdef/書かれたプロセスの番号のreaderrordef.rs"]
mod 書かれたプロセスの番号のreaderrordef;
#[path = "連絡先のファイルdef/書かれたプロセスの番号を読む.rs"]
mod 書かれたプロセスの番号を読む;
#[path = "連絡先のファイルdef/連絡先のwriteerrordef.rs"]
mod 連絡先のwriteerrordef;
#[path = "連絡先のファイルdef/連絡先のファイルのreaderrordef.rs"]
mod 連絡先のファイルのreaderrordef;

use std::time::{Duration, Instant};

use blitz_design::M不変Data;
use blitz_editor_core::{絶対ファイルパス, 読み書きする保存の形のバージョン};

pub(crate) use プロセスの番号def::プロセスの番号;
pub(crate) use プロセスの番号の欄def::プロセスの番号の欄;
pub(crate) use 書いた連絡先のファイルdef::書いた連絡先のファイル;
pub(crate) use 連絡先のwriteerrordef::連絡先のwriteError;
pub(crate) use 連絡先のファイルのreaderrordef::連絡先のファイルのreadError;

const 読み直しを続ける時間: Duration = Duration::from_secs(2);
const 読み直しの間隔: Duration = Duration::from_millis(50);

/// 連絡先のファイルとは、エディターの連絡先かランチャーの連絡先を保存する1つのファイルと、そのファイルの保存の形が読み書きする保存の形のバージョンの組のことである。
#[derive(Debug, Clone)]
pub(crate) struct 連絡先のファイル {
    ファイル: 絶対ファイルパス,
    読み書きするバージョン: 読み書きする保存の形のバージョン,
}

impl M不変Data for 連絡先のファイル {}

impl 連絡先のファイル {
    /// 連絡先を保存するファイルと、その保存の形が読み書きする保存の形のバージョンから作る。
    pub(crate) fn fromファイルと読み書きするバージョン(ファイル: 絶対ファイルパス, 読み書きするバージョン: 読み書きする保存の形のバージョン) -> Self {
        Self {
            ファイル, 読み書きするバージョン
        }
    }

    /// ファイルの中身を読む。無いことと読めないことを分けて返す。
    fn try_read内容(&self) -> Result<Vec<u8>, 連絡先のファイルのreadError> {
        self.ファイル.try_readバイト列().map_err(|失敗| match 失敗.kind() {
            std::io::ErrorKind::NotFound => 連絡先のファイルのreadError::連絡先が無い(self.ファイル.clone()),
            _ => 連絡先のファイルのreadError::ファイルを読めない(self.ファイル.clone(), 失敗),
        })
    }

    /// ファイルの中身を読む。無いか読めないときは、最大2秒、50ミリ秒ごとに読み直し、それでも読めなければ最後の失敗を返す。
    /// 頼む側は、ロックが取られているのに連絡先が無いか読めないとき、起動の途中(ロックを取ってから連絡先を書くまで)と重なったと考える。内容の誤りと保存の形のバージョンの断りは、読んだ後の判定であり、待っても変わらないので、ここでは待たない。
    pub(crate) fn try_read内容を待って(&self) -> Result<Vec<u8>, 連絡先のファイルのreadError> {
        let 期限 = Instant::now() + 読み直しを続ける時間;
        loop {
            match self.try_read内容() {
                Ok(内容) => return Ok(内容),
                Err(失敗) => {
                    let 残り = 期限.saturating_duration_since(Instant::now());
                    if 残り.is_zero() {
                        return Err(失敗);
                    }
                    std::thread::sleep(読み直しの間隔.min(残り));
                }
            }
        }
    }

    /// 前の起動が異常終了で残した連絡先のファイルを消す。無ければ何もしない。
    /// 前提: 呼んでよいのは、そのロックを取った呼び手だけである。ロックを持つ別のプロセスは、自分の連絡先のファイルを使っているためである。
    pub(crate) fn try_前の起動が残したファイルを消す(&self) -> std::io::Result<()> {
        match self.ファイル.try_消す() {
            Err(失敗) if 失敗.kind() == std::io::ErrorKind::NotFound => Ok(()),
            結果 => 結果,
        }
    }

    /// 一時ファイル経由で内容を書く。返す値が消えるときに、書いた連絡先のファイルを消す。
    pub(crate) fn try_write(&self, 内容: &[u8], 書くプロセスの番号: プロセスの番号) -> std::io::Result<書いた連絡先のファイル> {
        self.ファイル.try_一時ファイル経由で書き込む(内容)?;
        Ok(書いた連絡先のファイル::from連絡先のファイルとプロセスの番号(self.clone(), 書くプロセスの番号))
    }
}
