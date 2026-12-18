//! @explain @rejected @external nonzero の規則で塗る領域を台形に分ける工程。受け取るのは閉じた折れ線の列(輪郭)と画素の倍率で、返すのは、左右の縁のぼかしを付けた塗る所の台形と、水平な境目の外の縁のぼかしの四角形である(台形に分けた形)。
//! 輪郭の点の y と辺の交わる点の y で高さの区間に区切り、区間ごとに、真ん中の高さで水平でない辺を左から並べて巻き数を数え、0でない所を塗る台形にする。左右の辺が上の区間と同じ台形は、新しく作らず上の台形を下へ延ばしてつなぐ。
//! 輪郭が自分と交わっても、部分経路どうしが重なっても、重なった所は1枚の台形になるので、不透明度のある塗りと線が濃くならない(Canvas と同じ)。
//! 耳を切る方法で多角形を分ける案は、穴と重なりと自分と交わる輪郭を nonzero で扱えず、太らせた線の重なりも1枚にできないので採らなかった。

#[path = "台形に分けた塗り/塗る台形def.rs"]
mod 塗る台形def;
#[path = "台形に分けた塗り/延ばしている台形def.rs"]
mod 延ばしている台形def;
#[path = "台形に分けた塗り/横の範囲def.rs"]
mod 横の範囲def;
#[path = "台形に分けた塗り/水平でない辺def.rs"]
mod 水平でない辺def;
#[path = "台形に分けた塗り/縁のぼかし.rs"]
mod 縁のぼかし;
#[path = "台形に分けた塗り/辺の交わる高さ.rs"]
mod 辺の交わる高さ;
#[path = "台形に分けた塗り/高さの区間def.rs"]
mod 高さの区間def;

use blitz_art_nouveau_ornament::幾何::点;

use super::{ぼかしを付けた台形, 台形に分けた形, 四角形, 図形の頂点, 画素の倍率};
use 塗る台形def::塗る台形;
use 延ばしている台形def::延ばしている台形List;
use 横の範囲def::横の範囲;
use 水平でない辺def::水平でない辺;
use 高さの区間def::高さの区間;

// @explain 輪郭(閉じた折れ線。最後の点から最初の点へ戻る辺を持つ)の列を、nonzero の規則で塗る形。高さの区間を上から順に見て、区間に入る辺を足し、出た辺を除く。
// 水平な境目のぼかしは、つなぐ前の区間ごとの台形の上と下の横の範囲から求める。つないだ台形の境目では上と下の範囲の端が同じ値になるので、ぼかしは付かない。
pub(super) fn calc塗る形(輪郭list: &[Vec<点>], 画素の倍率: &画素の倍率) -> 台形に分けた形 {
    let mut 辺list = calc水平でない辺list(輪郭list);
    let 高さlist = calc区切る高さlist(&辺list);
    辺list.sort_by(|甲, 乙| 甲.上の端().y().total_cmp(&乙.上の端().y()));
    let mut 次に入る辺の番号 = 0;
    let mut 区間の中の辺list: Vec<水平でない辺> = Vec::new();
    let mut 延ばしている台形 = 延ばしている台形List::default();
    let mut 台形list: Vec<ぼかしを付けた台形> = Vec::new();
    let mut 水平なぼかしlist: Vec<四角形> = Vec::new();
    let mut 上の区間の下の範囲list: Vec<横の範囲> = Vec::new();
    for 隣り合う高さ in 高さlist.windows(2) {
        let 区間 = 高さの区間::from上から順の2つの高さ([隣り合う高さ[0], 隣り合う高さ[1]]);
        while let Some(辺) = 辺list.get(次に入る辺の番号).filter(|辺| 辺.上の端().y() <= 区間.上()) {
            区間の中の辺list.push(*辺);
            次に入る辺の番号 += 1;
        }
        区間の中の辺list.retain(|辺| 辺.下の端().y() >= 区間.下());
        let 区間の台形list = calc塗る台形list(&区間の中の辺list, 区間);
        let 上の範囲list: Vec<横の範囲> = 区間の台形list.iter().map(塗る台形::calc上の横の範囲).collect();
        水平なぼかしlist.extend(縁のぼかし::calc水平な境目のぼかしの四角形list(&上の区間の下の範囲list, &上の範囲list, 区間.上(), 画素の倍率));
        上の区間の下の範囲list = 区間の台形list.iter().map(塗る台形::calc下の横の範囲).collect();
        let 閉じた台形list = 延ばしている台形.区間の台形をつなぐ(&区間の台形list);
        台形list.extend(閉じた台形list.iter().map(|台形| 台形.toぼかしを付けた台形(画素の倍率)));
    }
    台形list.extend(延ばしている台形.into閉じた台形list().iter().map(|台形| 台形.toぼかしを付けた台形(画素の倍率)));
    if let Some(&最後の高さ) = 高さlist.last() {
        水平なぼかしlist.extend(縁のぼかし::calc水平な境目のぼかしの四角形list(&上の区間の下の範囲list, &[], 最後の高さ, 画素の倍率));
    }
    台形に分けた形::from台形listと水平なぼかしlist(台形list, 水平なぼかしlist)
}

fn calc水平でない辺list(輪郭list: &[Vec<点>]) -> Vec<水平でない辺> {
    輪郭list
        .iter()
        .flat_map(|輪郭| 輪郭.iter().zip(輪郭.iter().cycle().skip(1)).filter_map(|(始め, 終わり)| 水平でない辺::from輪郭の辺(*始め, *終わり)))
        .collect()
}

// @explain 高さの区間を区切る高さ。辺の端の y と辺の交わる点の y を、上から順に、同じ高さを1つにまとめて並べる。
fn calc区切る高さlist(辺list: &[水平でない辺]) -> Vec<f64> {
    let mut 高さlist: Vec<f64> = 辺list.iter().flat_map(|辺| [辺.上の端().y(), 辺.下の端().y()]).collect();
    高さlist.extend(辺の交わる高さ::calc交わる高さlist(辺list));
    高さlist.sort_by(f64::total_cmp);
    高さlist.dedup();
    高さlist
}

// @explain 1つの高さの区間の塗る台形。真ん中の高さで辺を左から並べ、巻き数が0から0でなくなる辺を左の辺、0に戻る辺を右の辺にする。
// 2つの部分経路が辺を共にするとき、同じ位置の辺の順によっては巻き数がそこで一度だけ0になる。前の台形の右の辺と同じ位置から始まる台形は前の台形につなぎ、間に縁のぼかしを付けない。
fn calc塗る台形list(区間の中の辺list: &[水平でない辺], 区間: 高さの区間) -> Vec<塗る台形> {
    let mut 左から順 = 区間の中の辺list.to_vec();
    左から順.sort_by(|甲, 乙| 甲.calc横の位置(区間.calc真ん中()).total_cmp(&乙.calc横の位置(区間.calc真ん中())));
    let (mut 巻き数, mut 左の辺) = (0, None);
    let mut 台形list: Vec<塗る台形> = Vec::new();
    for 辺 in 左から順 {
        let 前の巻き数 = 巻き数;
        巻き数 += 辺.巻き数への寄与();
        if 前の巻き数 == 0 && 巻き数 != 0 {
            let 前の台形につながるか = 台形list.last().is_some_and(|前の台形| 前の台形.右の辺().calc横の位置(区間.calc真ん中()) == 辺.calc横の位置(区間.calc真ん中()));
            左の辺 = Some(if 前の台形につながるか { 台形list.pop().map_or(辺, |前の台形| *前の台形.左の辺()) } else { 辺 });
        } else if 前の巻き数 != 0
            && 巻き数 == 0
            && let Some(左) = 左の辺.take()
        {
            台形list.push(塗る台形::from左右の辺と高さの区間(左, 辺, 区間));
        }
    }
    台形list
}
