//! 判断13と判断14の定量の基準を測るための試験専用の場面(判断19の細分の工程が組み上がるまでの間の材料)。
//! 1つの動的な直方体と1つの静的な直方体だけを、細分の工程の順(予測→接触点集合→履歴の併走→反復→速度の再構成→速度段階)で進める。
//! 本物の細分の工程は後続の作業が`blitz_sim`の一刻みの工程として組む。ここに置くのは、坂と落下の基準がこの作業の検収の材料であり、
//! 工程の完成を待つと判断13と判断14の式を実際に配置へ適用して測り直せないためである。
//! 参照: `_doc/設計/剛体の状態と接触.md`「判断19: 剛体は基本刻みを整数nで細分し、細分1本の中で予測・接触・反復・速度再構成・速度段階を回す」

#[path = "scene/錨の保持tests.rs"]
mod 錨の保持tests;
#[path = "scene/円錐を超えた接触点集合の読み取りdef.rs"]
mod 円錐を超えた接触点集合の読み取りdef;
#[path = "scene/cone_breach_record.rs"]
mod cone_breach_record;
#[path = "scene/落下tests.rs"]
mod 落下tests;
#[path = "scene/hold_limit_record.rs"]
mod hold_limit_record;
#[path = "scene/normal_iteration_record.rs"]
mod normal_iteration_record;
#[path = "scene/法線の乗数の合計tests.rs"]
mod 法線の乗数の合計tests;
#[path = "scene/numeric_contract_record.rs"]
mod numeric_contract_record;
#[cfg(test)]
#[path = "scene/量子化の周期tests.rs"]
mod 量子化の周期tests;
#[path = "scene/解放された法線反力tests.rs"]
mod 解放された法線反力tests;
#[path = "scene/場面の幾何.rs"]
mod 場面の幾何;
#[path = "scene/場面の設定def.rs"]
mod 場面の設定def;
#[path = "scene/sequential_projection_record.rs"]
mod sequential_projection_record;
#[path = "scene/滑走の減速tests.rs"]
mod 滑走の減速tests;
#[path = "scene/sliding_normal_impulse_record.rs"]
mod sliding_normal_impulse_record;
#[path = "scene/坂の遠方への平行移動tests.rs"]
mod 坂の遠方への平行移動tests;
#[path = "scene/坂test準備.rs"]
mod 坂test準備;
#[path = "scene/坂の幾何.rs"]
mod 坂の幾何;
#[path = "scene/坂の箱の保持と滑走def.rs"]
mod 坂の箱の保持と滑走def;
#[path = "scene/坂の場面の組み立ての指定def.rs"]
mod 坂の場面の組み立ての指定def;
#[path = "scene/坂の細分16tests.rs"]
mod 坂の細分16tests;
#[path = "scene/坂tests.rs"]
mod 坂tests;
#[path = "scene/slope_tolerance_scale_tests.rs"]
mod slope_tolerance_scale_tests;
#[path = "scene/場面の静止摩擦の解き方def.rs"]
mod 場面の静止摩擦の解き方def;
#[path = "scene/粘着の候補test準備.rs"]
mod 粘着の候補test準備;
#[path = "scene/sticking_candidate_record.rs"]
mod sticking_candidate_record;
#[path = "scene/粘着の候補tests.rs"]
mod 粘着の候補tests;
#[path = "scene/一つの箱と静的な直方体の場面def.rs"]
mod 一つの箱と静的な直方体の場面def;
#[path = "scene/一回の反復の結果def.rs"]
mod 一回の反復の結果def;
#[path = "scene/細分の非貫通.rs"]
mod 細分の非貫通;
#[path = "scene/細分の観測.rs"]
mod 細分の観測;
#[path = "scene/substep_sliding_fallback.rs"]
mod substep_sliding_fallback;
#[path = "scene/細分の求解.rs"]
mod 細分の求解;
#[path = "scene/細分の静止摩擦の逐次射影.rs"]
mod 細分の静止摩擦の逐次射影;
#[path = "scene/細分の工程.rs"]
mod 細分の工程;
#[path = "scene/細分の粘着の候補.rs"]
mod 細分の粘着の候補;
#[path = "scene/細分の粘着の行.rs"]
mod 細分の粘着の行;
#[path = "scene/細分の速度段階.rs"]
mod 細分の速度段階;
#[path = "scene/tolerance_boundary_record.rs"]
mod tolerance_boundary_record;
#[path = "scene/許容差の境界の走査def.rs"]
mod 許容差の境界の走査def;
#[path = "scene/許容差の境界tests.rs"]
mod 許容差の境界tests;
#[path = "scene/unsolved_system_reading.rs"]
mod unsolved_system_reading;
