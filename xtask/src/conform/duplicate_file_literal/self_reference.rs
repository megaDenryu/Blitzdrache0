//! 検査の対象の文字列を自分で列挙する台帳の一覧と、その一覧が台帳でなくなったことの検査。
//!
//! 台帳はどのファイルとどのファイルを結ぶかを書く場所であり、そこに並ぶ文字列は検査の対象そのものである。
//! 正本を別に持てないうえ、文字列を誤ればその台帳を使う検査が「読み取りに失敗した」として止まるか、
//! 対象を1つも見つけられずに止まるため、この検査が重ねて見る必要がない。
//!
//! 置き場ごと外さずに1件ずつ挙げるのは、検査の実装が本番のファイル名を持ったときに見逃さないためである。
//! 一覧へ載せてよいのは、検査の一部として対象の文字列を列挙する台帳だけである。新しい台帳を作ったら足す。
//! 判定に使うのは今の衝突の有無ではなく役割である。衝突で判定すると、対象の文字列を列挙しているのに
//! たまたま同名が他所に無い台帳を「載せてはいけない」ことになり、同名が現れた日に偽の違反へ変わる。

use super::super::リポジトリの中のソースの読み手の定義::リポジトリの中のソースの読み手;
use std::path::{Path, PathBuf};

use super::extract;
use crate::conform::error::規約検査Error;
use crate::conform::source_lexing;
use crate::conform::violation::違反;

/// 注意: 載せてよいのは、対象の文字列を列挙する検査の台帳だけである。
const 対象の文字列を列挙する台帳一覧: [&str; 62] = [
    "xtask/src/conform/depth_contract/table/camera.rs",
    "xtask/src/conform/depth_contract/table/camera_compare.rs",
    "xtask/src/conform/depth_contract/table/shadow.rs",
    "xtask/src/conform/drop_impl.rs",
    "xtask/src/conform/duplicate_file_literal/allowance/table.rs",
    "xtask/src/conform/duplicate_file_literal/allowance/table/other_files.rs",
    "xtask/src/conform/duplicate_file_literal/allowance/table/shader_files.rs",
    "xtask/src/conform/duplicate_file_literal/self_reference.rs",
    "xtask/src/conform/free_function_whole_type/ledger/table/blitz_app_app.rs",
    "xtask/src/conform/free_function_whole_type/ledger/table/blitz_app_other.rs",
    "xtask/src/conform/free_function_whole_type/ledger/table/blitz_render_other.rs",
    "xtask/src/conform/free_function_whole_type/ledger/table/blitz_render_renderer.rs",
    "xtask/src/conform/free_function_whole_type/ledger/table/blitz_render_vulkan.rs",
    "xtask/src/conform/free_function_whole_type/ledger/table/other_crates.rs",
    "xtask/src/conform/free_function_whole_type/ledger/table/xtask.rs",
    "xtask/src/conform/lighting_query_declaration/table.rs",
    "xtask/src/conform/行数の超過を許す台帳/超過を許すファイルの一覧.rs",
    "xtask/src/conform/module_import_boundary/table.rs",
    "xtask/src/conform/shader_binding/table/cloth_set.rs",
    "xtask/src/conform/shader_binding/table/geometry_set.rs",
    "xtask/src/conform/shader_binding/table/lighting_set.rs",
    "xtask/src/conform/shader_binding/table/material_set.rs",
    "xtask/src/conform/shader_binding/table/view_pass_set.rs",
    "xtask/src/conform/shader_binding/table/xpbd_bench_set.rs",
    "xtask/src/conform/shader_binding/table/重ね描きのセット.rs",
    "xtask/src/conform/shader_constant/table/atmosphere.rs",
    "xtask/src/conform/shader_constant/table/building_grid_source.rs",
    "xtask/src/conform/shader_constant/table/building_outline_catalog.rs",
    "xtask/src/conform/shader_constant/table/cloth.rs",
    "xtask/src/conform/shader_constant/table/editor_chunk_source.rs",
    "xtask/src/conform/shader_constant/table/auto_exposure.rs",
    "xtask/src/conform/shader_constant/table/clustered_lighting.rs",
    "xtask/src/conform/shader_constant/table/distant_environment.rs",
    "xtask/src/conform/shader_constant/table/instance_transform.rs",
    "xtask/src/conform/shader_constant/table/point_light_shadow.rs",
    "xtask/src/conform/shader_constant/table/rigid_body.rs",
    "xtask/src/conform/shader_constant/table/scene.rs",
    "xtask/src/conform/shader_constant/table/temporal_reconstruction.rs",
    "xtask/src/conform/shader_constant/table/time_step.rs",
    "xtask/src/conform/shader_constant/table/workgroup_threads.rs",
    "xtask/src/conform/shader_constant/table/xpbd_bench.rs",
    "xtask/src/conform/shader_constant/table/エディターの起動の引数.rs",
    "xtask/src/conform/shader_form/table.rs",
    "xtask/src/conform/shader_uniform_alias/table.rs",
    "xtask/src/conform/single_lighting_slot_write.rs",
    "xtask/src/conform/two_tier_fold_boundary.rs",
    "xtask/src/conform/type_metrics_ledger/ledger/table/blitz_app.rs",
    "xtask/src/conform/type_metrics_ledger/ledger/table/blitz_asset_compiler.rs",
    "xtask/src/conform/type_metrics_ledger/ledger/table/blitz_collision.rs",
    "xtask/src/conform/type_metrics_ledger/ledger/table/blitz_engine.rs",
    "xtask/src/conform/type_metrics_ledger/ledger/table/blitz_math.rs",
    "xtask/src/conform/type_metrics_ledger/ledger/table/blitz_render.rs",
    "xtask/src/conform/type_metrics_ledger/ledger/table/blitz_sim.rs",
    "xtask/src/conform/type_metrics_ledger/ledger/table/editor_server.rs",
    "xtask/src/conform/type_metrics_ledger/ledger/table/other_crates.rs",
    "xtask/src/conform/type_metrics_ledger/ledger/table/xtask.rs",
    "xtask/src/conform/type_metrics_ledger/ledger/table/ネイティブ版エディター.rs",
    "xtask/src/conform/wording_contract/table/atmosphere_readback.rs",
    "xtask/src/conform/wording_contract/table/cloth_xpbd_reference.rs",
    "xtask/src/conform/wording_contract/table/exit_report.rs",
    "xtask/src/conform/wording_contract/table/shader_reload.rs",
    "xtask/src/conform/wording_contract/table/xpbd_solver_bench.rs",
];

/// 走査で得るパスの区切り文字は実行環境で変わるため、斜線へ揃えてから一覧と照合する。
fn 一覧の表記へ揃える(パス: &Path) -> String {
    パス.to_string_lossy().replace('\\', "/")
}

pub(super) fn 台帳のファイルか(パス: &Path) -> bool {
    対象の文字列を列挙する台帳一覧.contains(&一覧の表記へ揃える(パス).as_str())
}

/// 一覧に載っているのに台帳でなくなったファイルを違反として報告し、一覧からの削除を強制する。
/// 台帳であることの印は、対象の文字列(ファイル名らしい文字列リテラル)を1つ以上列挙していることである。
pub(super) fn try_一覧の陳腐化を検査する(読み手: &リポジトリの中のソースの読み手) -> Result<Vec<違反>, 規約検査Error> {
    let mut 違反一覧 = Vec::new();
    for 台帳 in 対象の文字列を列挙する台帳一覧 {
        let 内容 = 読み手.try_読む(Path::new(台帳))?;
        if !対象の文字列を列挙しているか(&内容) {
            違反一覧.push(違反::ファイル単位(
                PathBuf::from(台帳),
                "台帳の一覧に載っているが、対象の文字列を1つも列挙していない(台帳でなくなったので一覧から削除する)".to_string(),
            ));
        }
    }
    Ok(違反一覧)
}

fn 対象の文字列を列挙しているか(内容: &str) -> bool {
    source_lexing::文字列リテラル一覧(内容).iter().any(|断片| extract::拡張子を含むか(&断片.中身))
}
