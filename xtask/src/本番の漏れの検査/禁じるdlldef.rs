//! 禁じるDLL: 本番の実行ファイルの取り込みの表(通常の取り込みと遅延の取り込み)に出てはならないDLLの名前の規則と、その一覧。
//!
//! 標準ライブラリのDLLが取り込まれるのは、組む環境の指定(`-C prefer-dynamic`)が本番のビルドに漏れたときである。依存の解決の検査では見つからないため、組んだ後のこの検査が捕まえる唯一の層になる。
//! DLLの名前の文字列はここの1か所に持つ。名前は大文字と小文字を区別せずに比べる。

use crate::peの表の読み取り::DLLの名前;

/// エンジンの共有DLLのファイル名。
pub(crate) const 共有DLLのファイル名: &str = "blitz_engine_shared.dll";
/// ゲームのDLLのファイル名。
pub(crate) const ゲームのDLLのファイル名: &str = "blitz_game_rules_dll.dll";
/// 標準ライブラリのDLLのファイル名の前置き。Rust の標準ライブラリのDLLは `std-` に版を表す文字列を続けた名前である。
pub(crate) const 標準ライブラリのDLLのファイル名の前置き: &str = "std-";

#[derive(Clone, Copy)]
pub(super) enum 禁じるDLL {
    名前が一致(&'static str),
    前置きが一致(&'static str),
}

impl 禁じるDLL {
    /// 本番の実行ファイルに出てはならないDLLの規則の全部。
    pub(super) const 全部: [Self; 3] = [
        Self::前置きが一致(標準ライブラリのDLLのファイル名の前置き),
        Self::名前が一致(共有DLLのファイル名),
        Self::名前が一致(ゲームのDLLのファイル名),
    ];

    /// 取り込みの表に出るDLLの名前が、この規則に当たるか。大文字と小文字を区別しない。
    pub(super) fn 当たるか(self, 名前: &DLLの名前) -> bool {
        match self {
            Self::名前が一致(ファイル名) => 名前.大文字と小文字を区別せず等しいか(ファイル名),
            Self::前置きが一致(前置き) => 名前.大文字と小文字を区別せず前置きで始まるか(前置き),
        }
    }

    /// 取り込みの表の名前のうち、規則のどれかに当たるもの。
    pub(super) fn 当たる名前を集める(取り込み: &[DLLの名前]) -> Vec<String> {
        取り込み.iter().filter(|名前| Self::全部.iter().any(|規則| 規則.当たるか(名前))).map(ToString::to_string).collect()
    }
}
