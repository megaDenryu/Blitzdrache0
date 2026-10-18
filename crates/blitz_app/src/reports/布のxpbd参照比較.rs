//! 布のXPBDの参照比較の報告(Issue #36「検証」)。終了時にGPUから読み戻した布の粒子とラグランジュ乗数を、同じ初期条件・同じ刻み数・
//! 同じ反復回数で回したCPUの参照計算(正典式)と突き合わせ、機械可読な行として標準出力へ出す。
//! 判定は`cargo xtask cloth-xpbd-reference`がこの出力を読んで行い、ここは事実の行だけを出す。
//! 突き合わせは`comparison`、反復回数と刻み幅を変えたときの硬さは`stiffness`、曲げのコンプライアンスを変えたときの硬さは`曲げの剛性`、行の文言は`lines`が持つ。

#[path = "布のxpbd参照比較/comparison.rs"]
mod comparison;
#[path = "布のxpbd参照比較/lines.rs"]
mod lines;
#[path = "布のxpbd参照比較/stiffness.rs"]
mod stiffness;
#[path = "布のxpbd参照比較/曲げの剛性.rs"]
mod 曲げの剛性;

use blitz_render::レンダラーError;
use blitz_render::布素材def::布の読み戻し;

use crate::app::布の参照比較def::布の参照比較;
use crate::cli::参照比較の題材の形;

pub(crate) fn 参照比較を表示する(比較: &布の参照比較, 読み戻し: Option<Result<Option<布の読み戻し>, レンダラーError>>) {
    lines::題材を出す(比較);
    let 読み戻し = match 読み戻し {
        Some(Ok(Some(読み戻し))) => 読み戻し,
        Some(Ok(None)) => return lines::中止を出す("レンダラーが布を持っていない"),
        Some(Err(誤り)) => return lines::中止を出す(&format!("読み戻しに失敗した: {誤り}")),
        None => return lines::中止を出す("レンダラーが生成されなかった"),
    };
    let 参照 = match 比較.try_参照計算を回す() {
        Ok(参照) => 参照,
        Err(誤り) => return lines::中止を出す(&format!("CPUの参照計算を作れない: {誤り}")),
    };
    let 突き合わせ = match comparison::try_突き合わせる(&読み戻し, &参照) {
        Ok(突き合わせ) => 突き合わせ,
        Err(誤り) => return lines::中止を出す(&format!("読み戻した位置を作れない: {誤り}")),
    };
    lines::差を出す(&突き合わせ);
    lines::拘束違反を出す(&突き合わせ, &参照);
    // 硬さの記録はCPUだけで長く回すため、題材の形で分ける。垂直に吊るした布は距離の硬さ(反復回数と刻み幅)、水平に敷いた布は曲げの硬さを読む。
    match 比較.題材().題材の形 {
        参照比較の題材の形::垂直に吊るして上端の行を固定 => stiffness::硬さを出す(比較),
        参照比較の題材の形::水平に敷いて上端の行を固定 | 参照比較の題材の形::水平に敷いて上端の行と右端の列を固定 | 参照比較の題材の形::水平に敷いて上端の左の一点を固定 => {
            曲げの剛性::曲げの硬さを出す(比較)
        }
    }
}
