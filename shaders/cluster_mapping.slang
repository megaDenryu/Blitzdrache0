// クラスタ格子の写像の算術。束縛先を1つも読まず、受け取るのは写像のパラメータと画素または添字だけである。
// 画素段(セルを検索する向き)と選別のコンピュート(セルの錐台と直方体を作る向き)の両方がこの1つを取り込む。
// 注意: この式は`crates/blitz_render/src/クラスタ多光源/`のコピーである。正本はRust側にあり、
// 単精度で組んだ同じ式との食い違いを`crates/blitz_render/src/テストツール/契約/単精度のコピーの一致.rs`が測っている。
// 注意: シェーダー内識別子はASCII(CLAUDE.md「命名」)。

// 実数の位置以下で最大の添字。非数と負は0へ、上限より大きい位置は上限へ張り付ける。
// 正本は`crates/blitz_render/src/numeric/床の添字.rs`である。
uint clusterFloorIndex(float realPosition, uint maxIndex)
{
    if (isnan(realPosition) || realPosition <= 0.0)
    {
        return 0;
    }
    if (realPosition >= float(maxIndex))
    {
        return maxIndex;
    }
    return min(uint(floor(realPosition)), maxIndex);
}

// 画素が属するタイルの添字。画素は中心で所属を決め、画素数の外へ出た画素は端のタイルへ入れる。
// 注意: 積を32ビットで作る。画素数は交換列が作れる寸法(2の14乗以下)、分割数は仮置きで16以下であり、
// 積は2の20乗を超えない。
uint clusterTileIndexOfPixel(uint pixel, uint extent, uint divisions)
{
    return min((2 * pixel + 1) * divisions / (2 * extent), divisions - 1);
}

// 映し方の番号。CPU正本の`crates/blitz_render/src/vulkan/シェーダーへ渡す映し方の番号def.rs`と同じ値でなければならない。
static const uint clusterPerspectiveProjection = 0;
static const uint clusterOrthographicProjection = 1;

// 透視投影で奥行きが属する薄切りの添字。近と遠の比の対数で刻む。近より手前は薄切り0、遠より奥は最後の薄切りへ入れる。
uint clusterDepthSliceOfViewDepth(float viewDepth, float nearDepth, float farDepth, uint divisions)
{
    float realSlice = log(viewDepth / nearDepth) / log(farDepth / nearDepth) * float(divisions);
    return clusterFloorIndex(realSlice, divisions - 1);
}

// 透視投影の薄切りの境界の奥行き。境界の番号は0から分割数までを取る。
float clusterSliceBoundViewDepth(uint boundNumber, float nearDepth, float farDepth, uint divisions)
{
    return nearDepth * pow(farDepth / nearDepth, float(boundNumber) / float(divisions));
}

// 平行投影で奥行きが属する薄切りの添字。近から遠までを等間隔に刻む。近より手前は薄切り0、遠より奥は最後の薄切りへ入れる。
// 正本は`crates/blitz_render/src/クラスタ多光源/平行投影の奥行きの薄切り.rs`、単精度のコピーは`crates/blitz_render/src/テストツール/契約/平行投影の単精度のコピーtest準備.rs`である。
uint clusterOrthographicDepthSliceOfViewDepth(float viewDepth, float nearDepth, float farDepth, uint divisions)
{
    float realSlice = (viewDepth - nearDepth) / (farDepth - nearDepth) * float(divisions);
    return clusterFloorIndex(realSlice, divisions - 1);
}

// 平行投影の薄切りの境界の奥行き。境界の番号は0から分割数までを取る。
float clusterOrthographicSliceBoundViewDepth(uint boundNumber, float nearDepth, float farDepth, uint divisions)
{
    return nearDepth + (farDepth - nearDepth) * (float(boundNumber) / float(divisions));
}

// 映し方の番号に従って、奥行きが属する薄切りの添字を選ぶ。画素段がセルを検索する向きはこの1つを通る。
uint clusterDepthSliceForProjection(uint projection, float viewDepth, float nearDepth, float farDepth, uint divisions)
{
    if (projection == clusterOrthographicProjection)
    {
        return clusterOrthographicDepthSliceOfViewDepth(viewDepth, nearDepth, farDepth, divisions);
    }
    return clusterDepthSliceOfViewDepth(viewDepth, nearDepth, farDepth, divisions);
}

// タイルが占める正規化装置座標の区間。xが左端、yが右端であり、左端が-1、右端が+1である。
float2 clusterTileNdcRange(uint index, uint divisions)
{
    float tileWidth = 2.0 / float(divisions);
    float lower = float(index) * tileWidth - 1.0;
    return float2(lower, lower + tileWidth);
}

// 3軸の添字を1本の添字へ畳む。横が最も速く変わり、次に縦、最後に奥行きである。
uint clusterFlatCellIndex(uint3 cell, uint3 divisions)
{
    return (cell.z * divisions.y + cell.y) * divisions.x + cell.x;
}

// 1本の添字を3軸の添字へ戻す。畳む向きと同じ規約を使う。
uint3 clusterCellOfFlatIndex(uint flatIndex, uint3 divisions)
{
    return uint3(
        flatIndex % divisions.x,
        (flatIndex / divisions.x) % divisions.y,
        flatIndex / (divisions.x * divisions.y));
}

// そのセルが使うクラスタ光添字列の開始位置。セルごとに同じ長さの区間を割り当てるため、開始位置は添字で決まる。
uint clusterLightIndexStart(uint flatIndex, uint perCellCapacity)
{
    return flatIndex * perCellCapacity;
}
