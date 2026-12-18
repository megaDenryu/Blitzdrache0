//! @explain @contract @see コード健康診断の指定とは、`cargo xtask verify` を、どの範囲(`コード健康診断の範囲`)で、段が落ちたあとにどう進めて、どのファイルを対象にするかを引数から読んだもののことである。
//!
//! 落ちたあとの進め方は、既定が全部の段を最後まで走らせる形であり、`--fail-fast` を付けたときだけ最初に落ちた段で止める(使い分けは `sequence.rs` の冒頭)。
//! 範囲を指定する引数は1つだけ受け付け、全部のファイルを見る範囲(マージの前・定期)は `--changed-since` と一緒に付けられない。

use super::コード健康診断の実行error::コード健康診断の実行Error;
use super::コード健康診断の範囲def::コード健康診断の範囲;
use crate::conform::検査対象の絞りdef::変えたファイルだけを指定する引数;

pub(crate) const 最初の失敗で止める指定の引数: &str = "--fail-fast";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum 失敗後の進め方 {
    全部の段を走らせる,
    最初の失敗で止める,
}

impl 失敗後の進め方 {
    /// @contract @purpose 履歴の行の「失敗後の進め方」へ書く名前。識別子を改名しても変わらないよう、識別子とは別に決めた文字列にする。
    pub fn 記録に書く名前(&self) -> &'static str {
        match self {
            Self::全部の段を走らせる => "全部の段を走らせる",
            Self::最初の失敗で止める => "最初の失敗で止める",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct コード健康診断の指定 {
    範囲: コード健康診断の範囲,
    失敗後の進め方: 失敗後の進め方,
    /// @explain 規約検査の段へ `--changed-since` で渡す git の参照。無ければ規約検査は全部のファイルを見る。
    変えたファイルの参照: Option<String>,
}

impl コード健康診断の指定 {
    /// @explain 引数を付けない指定。途中のコード健康診断を、全部の段を走らせる形で回す。
    pub fn 既定() -> Self {
        Self {
            範囲: コード健康診断の範囲::途中のコード健康診断,
            失敗後の進め方: 失敗後の進め方::全部の段を走らせる,
            変えたファイルの参照: None,
        }
    }

    pub fn 変えたファイルの参照(&self) -> Option<&str> {
        self.変えたファイルの参照.as_deref()
    }

    pub fn 範囲(&self) -> コード健康診断の範囲 {
        self.範囲
    }

    pub fn 失敗後の進め方(&self) -> 失敗後の進め方 {
        self.失敗後の進め方
    }

    /// @contract @explain 段を走らせる前に、ビルドの出力を全部消す回か。定期のクリーンビルドの回だけが消す。
    pub fn ビルドの出力を全消去してから実行するか(&self) -> bool {
        self.範囲 == コード健康診断の範囲::定期のクリーンビルドの健康診断
    }

    /// @contract @explain `verify` コマンドの引数から指定を読む。未定義の引数は、無視せずエラーとして返す。
    pub fn try_from引数(引数list: &[String]) -> Result<Self, コード健康診断の実行Error> {
        let mut 指定 = Self::既定();
        let mut 残り = 引数list.iter();
        while let Some(引数) = 残り.next() {
            if let Some(範囲) = コード健康診断の範囲::from指定する引数(引数) {
                指定.try_set範囲(範囲)?;
            } else if 引数 == 最初の失敗で止める指定の引数 {
                指定.失敗後の進め方 = 失敗後の進め方::最初の失敗で止める;
            } else if 引数 == 変えたファイルだけを指定する引数 {
                let 参照 = 残り.next().ok_or(コード健康診断の実行Error::引数に値が無い { 引数: 引数.clone() })?;
                指定.変えたファイルの参照 = Some(参照.clone());
            } else {
                return Err(コード健康診断の実行Error::知らない引数 { 引数: 引数.clone() });
            }
        }
        // @contract @purpose マージの直前と定期の回は全部のファイルを見る約束であり、絞り込みとは両立しないため、未定義の引数と同じくエラーにする。
        if let (Some(一方), Some(_)) = (指定.範囲.指定する引数(), &指定.変えたファイルの参照) {
            return Err(コード健康診断の実行Error::一緒に付けられない引数 {
                一方, 他方: 変えたファイルだけを指定する引数
            });
        }
        Ok(指定)
    }

    // @contract @purpose 範囲を決める引数は1つだけ受け付ける。2つ指定すると、どちらの列を実行するかが決まらないためエラーにする。
    fn try_set範囲(&mut self, 範囲: コード健康診断の範囲) -> Result<(), コード健康診断の実行Error> {
        match (self.範囲.指定する引数(), 範囲.指定する引数()) {
            (Some(一方), Some(他方)) if 一方 != 他方 => return Err(コード健康診断の実行Error::一緒に付けられない引数 { 一方, 他方 }),
            _ => {}
        }
        self.範囲 = 範囲;
        Ok(())
    }
}
