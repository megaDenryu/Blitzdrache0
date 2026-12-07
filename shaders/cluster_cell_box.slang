// 平行投影でセルが占めるビュー空間の直方体と、そこへ余裕を掛ける工程と、局所光の影響範囲の球との交差の判定。
// 受け取るのはセルの3軸の添字と写像のパラメータ、または直方体と球である。束縛先を1つも読まない。
// 注意: この形は`crates/blitz_render/src/クラスタ多光源/`の`平行投影のセルの対応.rs`と`クラスタ格子のセルの直方体def.rs`のコピーであり、
// 単精度の式のコピーは`crates/blitz_render/src/テストツール/契約/平行投影の単精度のコピーtest準備.rs`である。式を変えるときは3つを同時に変える。
// 錐台(`cluster_cell_frustum.slang`)と別に置くのは、平行投影では側面が原点を通らず、横と縦の広がりが奥行きに依らない長さになるためである。
// 余裕の2つの定数は錐台と同じものを使う。奥行きの余裕は、等間隔の刻みの往復の食い違いが遠の単精度の刻みで決まるため、
// 境界の奥行きでなく遠へ相対量を掛けた長さにする(正本と理由は`crates/blitz_render/src/クラスタ多光源/セルの境界の余白.rs`)。
// 注意: シェーダー内識別子はASCII(CLAUDE.md「命名」)。

import cluster_cell_frustum;
import cluster_mapping;

// 判定に使うセルの直方体。奥行きの区間と、ビュー空間の横と縦の成分の区間(メートル)で表す。
struct ClusterCellBox
{
    float2 depthRange;
    float2 horizontalRange;
    float2 verticalRange;
};

// 平行投影の薄切りが占める奥行きの区間へ余裕を掛けた区間。手前の端の薄切りは0まで、奥の端の薄切りは無限まで伸ばす。
float2 clusterOrthographicMarginedDepthRange(uint slice, float nearDepth, float farDepth, uint divisions)
{
    float widening = farDepth * clusterDepthMarginRatio;
    float lower = slice == 0 ? 0.0
                             : clusterOrthographicSliceBoundViewDepth(slice, nearDepth, farDepth, divisions) - widening;
    float upper = slice + 1 >= divisions
                      ? 1.0e30
                      : clusterOrthographicSliceBoundViewDepth(slice + 1, nearDepth, farDepth, divisions) + widening;
    return float2(lower, upper);
}

// セルが占める直方体。正規化装置座標の縦は下が正でビュー空間の縦は上が正であるため、縦は符号が反転して上下の順序も入れ替わる。
ClusterCellBox clusterCellBoxOf(uint3 cell, uint3 divisions, uint2 extent, float2 depthRange, float2 halfExtent)
{
    float2 horizontalNdc = clusterMarginedTileNdcRange(cell.x, divisions.x, extent.x);
    float2 verticalNdc = clusterMarginedTileNdcRange(cell.y, divisions.y, extent.y);
    ClusterCellBox box;
    box.depthRange = clusterOrthographicMarginedDepthRange(cell.z, depthRange.x, depthRange.y, divisions.z);
    box.horizontalRange = horizontalNdc * halfExtent.x;
    box.verticalRange = float2(-verticalNdc.y, -verticalNdc.x) * halfExtent.y;
    return box;
}

// 成分が区間の外へ出ている長さ。内側なら0である。
float clusterOutsideLength(float component, float2 range)
{
    return max(max(range.x - component, component - range.y), 0.0);
}

// ビュー空間の球がこの直方体と交わるか。球の中心から直方体の最近点までの距離で判定するため、偽陰性も偽陽性も出さない。
// 境界で接する球は交わるとみなす。
bool clusterBoxIntersectsSphere(ClusterCellBox box, float3 center, float radius)
{
    float depthOutside = clusterOutsideLength(-center.z, box.depthRange);
    float horizontalOutside = clusterOutsideLength(center.x, box.horizontalRange);
    float verticalOutside = clusterOutsideLength(center.y, box.verticalRange);
    return depthOutside * depthOutside + horizontalOutside * horizontalOutside + verticalOutside * verticalOutside
        <= radius * radius;
}
