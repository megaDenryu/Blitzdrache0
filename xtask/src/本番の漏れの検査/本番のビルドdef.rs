//! 本番のビルド: 配布するゲームのビルドと、配るエディターのビルドの2つ。
//!
//! 本番のビルドを組むコマンド(計測用のリリースのビルドと `cargo xtask installer`)と、依存の解決の検査(`cargo tree`)は、パッケージの選択と機能の指定をこの型から作る。
//! 同じ定数から作るのは、組む構成と検査する構成が食い違い、検査が組まれないものを見て合格することを防ぐためである。
//! どちらの本番のビルドも、ターゲットを指定せず(組む機械が動く三つ組で組み)、機能を指定しない。ターゲットか機能を足すときは、このファイルの引数の組み立てに足せば、組む側と検査する側の両方に効く。
//! 組む手順(依存の解決の検査・環境変数を外す・組む・取り込みの検査)は `本番のビルドの構築.rs` の `try_リリースで構築する` に閉じる。
//! 参照: `_doc/設計/試遊のDLLの実装の設計.md` の3.5

use blitz_file::絶対ファイルパス;

use super::本番の漏れの検査errordef::本番の漏れの検査Error;
use super::禁じるdlldef::禁じるDLL;
use super::禁じるクレートdef::禁じるクレート;
use super::解決したクレートdef::解決したクレートSet;
use crate::conform::依存の白リスト::ゲームの実行ファイルのクレート名;
use crate::peの表の読み取り::PEの表;
use crate::インストーラーの組み立て::パッケージ名def::パッケージ名;

/// 配るエディターの実行ファイルのクレートの名前(仮の名前。裁定待ちの語)。cargo は実行ファイルにパッケージ名と同じ名前を付ける。名前の正本はここの1か所である。
const エディターの実行ファイルのクレート名: パッケージ名 = パッケージ名::from定数(エディターのクレート名);
/// 配るエディターの実行ファイルのクレートの名前の字面。配布するゲームのビルドが禁じるクレートの規則も、これを読む。
pub(super) const エディターのクレート名: &str = "blitz_editor";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 本番のビルド {
    配布するゲーム,
    配るエディター,
}

impl 本番のビルド {
    /// 検査する本番のビルドの全部。
    pub const 全部: [Self; 2] = [Self::配布するゲーム, Self::配るエディター];

    /// 報告とエラーの文言に使うビルドの名前。
    pub const fn 名前(self) -> &'static str {
        match self {
            Self::配布するゲーム => "配布するゲームのビルド",
            Self::配るエディター => "配るエディターのビルド",
        }
    }

    /// 組むパッケージ。ゲームは依存の白リストの台帳が名指すゲームの実行ファイルのクレート、エディターは配る実行ファイルのクレートである。
    pub(crate) const fn パッケージ名(self) -> パッケージ名 {
        match self {
            Self::配布するゲーム => パッケージ名::from定数(ゲームの実行ファイルのクレート名()),
            Self::配るエディター => エディターの実行ファイルのクレート名,
        }
    }

    /// 組むときに指定する機能。どちらの本番のビルドも、機能を指定しない。
    const fn 機能の指定(self) -> &'static [&'static str] {
        match self {
            Self::配布するゲーム | Self::配るエディター => &[],
        }
    }

    /// 本番のビルドを組む `cargo build` の引数。
    pub(super) fn リリースのビルドの引数(self) -> Vec<String> {
        [String::from("build"), String::from("--release")].into_iter().chain(self.パッケージと機能の引数()).collect()
    }

    /// 依存の解決を求める `cargo tree` の引数。通常の依存だけを、版の付いたクレートの名前の行で求める。
    pub(super) fn 依存の解決の引数(self) -> Vec<String> {
        ["tree", "--edges", "normal", "--prefix", "none", "--format", "{p}"].into_iter().map(String::from).chain(self.パッケージと機能の引数()).collect()
    }

    /// 組むパッケージの選択と機能の指定。組む側と検査する側が同じ値を使う。
    fn パッケージと機能の引数(self) -> Vec<String> {
        let mut 引数list = vec![String::from("--package"), self.パッケージ名().to_string()];
        let 機能 = self.機能の指定();
        if !機能.is_empty() {
            引数list.push(String::from("--features"));
            引数list.push(機能.join(","));
        }
        引数list
    }

    /// 依存の解決に、禁じるクレートが無いことを確かめる。組まずに、cargo tree の結果だけを見る。見つけたクレートは全部、エラーに載せる。
    pub(super) fn check依存の解決に禁じるクレートが無いこと(self) -> Result<(), 本番の漏れの検査Error> {
        let 解決 = 解決したクレートSet::try_readビルド(self)?;
        let 見つけたクレートlist = 解決.find禁じるクレート(&禁じるクレート::規則(self));
        if !見つけたクレートlist.is_empty() {
            return Err(本番の漏れの検査Error::禁じるクレートが入っている {
                ビルド: self,
                クレート名list: 見つけたクレートlist,
            });
        }
        println!("[xtask] {}の依存の解決を確かめた: 通常の依存のクレート{}件に、禁じるクレートは無い", self.名前(), 解決.件数());
        Ok(())
    }

    /// 組んだ実行ファイルの取り込みの表と遅延の取り込みの表に、標準ライブラリのDLL・共有DLL・ゲームのDLLが無いことを確かめる。表を読めないときは合格にしない。
    pub(super) fn check組んだ実行ファイルに禁じるdllが無いこと(self, 実行ファイル: &絶対ファイルパス) -> Result<(), 本番の漏れの検査Error> {
        let 表 = PEの表::try_readファイル(実行ファイル).map_err(|理由| 本番の漏れの検査Error::取り込みの表を読めなかった {
            ビルド: self,
            実行ファイル: 実行ファイル.clone(),
            理由,
        })?;
        let 取り込み = 表.取り込みの表();
        let 通常の取り込みlist = 禁じるDLL::当たる名前を集める(取り込み.通常の取り込み());
        let 遅延の取り込みlist = 禁じるDLL::当たる名前を集める(取り込み.遅延の取り込み());
        if !通常の取り込みlist.is_empty() || !遅延の取り込みlist.is_empty() {
            return Err(本番の漏れの検査Error::禁じるDLLを取り込んでいる {
                ビルド: self,
                実行ファイル: 実行ファイル.clone(),
                通常の取り込みlist,
                遅延の取り込みlist,
            });
        }
        println!(
            "[xtask] {}の実行ファイルの取り込みの表を確かめた: 通常{}件・遅延{}件に、禁じるDLLは無い",
            self.名前(),
            取り込み.通常の取り込み().len(),
            取り込み.遅延の取り込み().len()
        );
        Ok(())
    }
}
