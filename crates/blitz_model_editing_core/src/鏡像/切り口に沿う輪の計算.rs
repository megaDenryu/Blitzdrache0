//! @explain 面と鏡の面の交線上で外周の終点と始点を結び、残る部分ごとに輪を取り出す。
use super::切った後の頂点番号def::切った後の頂点番号;
use super::残る外周def::残る外周;
use super::鏡の面で切った頂点def::鏡の面で切った頂点;

pub(super) fn calc切り口でつないだ輪list(mut 外周list: Vec<残る外周>, 頂点list: &[鏡の面で切った頂点]) -> Vec<残る外周> {
    if 外周list.len() < 2 {
        return 外周list;
    }
    let 次の外周 = calc次の外周の添字list(&外周list, 頂点list);
    let mut 輪list = Vec::new();
    for 開始 in 0..外周list.len() {
        if 外周list[開始].頂点list.is_empty() {
            continue;
        }
        let mut 輪 = 残る外周 {
            最初の角: 外周list[開始].最初の角,
            頂点list: Vec::new(),
        };
        let mut 今 = 開始;
        loop {
            let 外周 = &mut 外周list[今];
            輪.最初の角 = 輪.最初の角.min(外周.最初の角);
            輪.頂点list.append(&mut 外周.頂点list);
            今 = 次の外周[今];
            if 今 == 開始 {
                break;
            }
        }
        輪list.push(輪);
    }
    輪list
}

fn calc次の外周の添字list(外周list: &[残る外周], 頂点list: &[鏡の面で切った頂点]) -> Vec<usize> {
    let 始点 = |外周: &残る外周| 外周.頂点list[0];
    let 終点 = |外周: &残る外周| 外周.頂点list[外周.頂点list.len() - 1];
    let 成分 = |点: 切った後の頂点番号, 軸: usize| {
        let 位置 = 点.列の要素(頂点list).位置;
        f64::from([位置.x(), 位置.y(), 位置.z()][軸].値())
    };
    // @explain 交点の広がりが最も大きい成分なら、どの向きの面でも交線上の順番が得られる。
    let 幅 = |軸| {
        let (小, 大) = 外周list
            .iter()
            .flat_map(|外周| [始点(外周), 終点(外周)])
            .map(|点| 成分(点, 軸))
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(小, 大), 値| (小.min(値), 大.max(値)));
        大 - 小
    };
    let 軸 = (1..3).fold(0, |最大, 軸| if 幅(軸) > 幅(最大) { 軸 } else { 最大 });
    let mut 始点で並べた添字list: Vec<_> = (0..外周list.len()).collect();
    let mut 終点で並べた添字list = 始点で並べた添字list.clone();
    始点で並べた添字list.sort_by(|&一方の添字, &他方の添字| 成分(始点(&外周list[一方の添字]), 軸).total_cmp(&成分(始点(&外周list[他方の添字]), 軸)));
    終点で並べた添字list.sort_by(|&一方の添字, &他方の添字| 成分(終点(&外周list[一方の添字]), 軸).total_cmp(&成分(終点(&外周list[他方の添字]), 軸)));
    let mut 次の外周 = vec![0; 外周list.len()];
    for (終点の添字, 始点の添字) in 終点で並べた添字list.into_iter().zip(始点で並べた添字list) {
        次の外周[終点の添字] = 始点の添字;
    }
    次の外周
}
