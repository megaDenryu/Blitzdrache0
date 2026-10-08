//! シェーダー以外で、正本を1箇所へ寄せられない文字列の台帳。判定の手順は`allowance`が、台帳の型と束ねは親が持つ。

use super::寄せられない文字列;

const ビルドスクリプトとの契約: &str = "blitz_shader_spirvのビルドスクリプトが読む入力の名前であり、blitz_appの本体も同じ入力を実行中に読む。ビルドスクリプトのモジュールは本体から参照できないため、両側が同じ文字列を持つほかない";
const 別々のディレクトリのモジュールの根: &str =
    "mod.rs はモジュールの根のファイルの規約上の名前であり、2つの出現は正本と写しの定数の突き合わせが別々のディレクトリの別々のファイルを名指すものである。同じファイルを指していないため、寄せる先の正本が無い";
const 正本のファイルを名指す検査: &str = "blitz_designはRustの規則により日本語のモジュールを #[path] でファイル名を書いて宣言するほかなく、xtaskの設計オントロジーの検査はマーカーの正本をファイルのパスで見分ける。xtaskはblitz_designのソースの置き場を定数として参照できないため、両側が同じ文字列を持つほかない";

/// 注意: この一覧への追加は、正本を1箇所へ寄せられないと示せたときだけ許す。減らす方向にのみ動かす。
pub(super) const 一覧: [寄せられない文字列; 3] = [
    寄せられない文字列 {
        文字列: "slangc.exe",
        現れてよい場所一覧: &["crates/blitz_shader_spirv/シェーダーのビルド/スラングコンパイラの所在.rs", "crates/blitz_app/src/hot_reload/slangc.rs"],
        寄せられない理由: ビルドスクリプトとの契約,
    },
    寄せられない文字列 {
        文字列: "設計解釈マーカー.rs",
        現れてよい場所一覧: &["crates/blitz_design/src/lib.rs", "xtask/src/conform/設計オントロジーの規約検査/marker_canonical_file.rs"],
        寄せられない理由: 正本のファイルを名指す検査,
    },
    寄せられない文字列 {
        文字列: "mod.rs",
        現れてよい場所一覧: &["xtask/src/conform/shader_constant/table/rigid_body.rs", "xtask/src/conform/shader_constant/table/スモークの計画.rs"],
        寄せられない理由: 別々のディレクトリのモジュールの根,
    },
];
