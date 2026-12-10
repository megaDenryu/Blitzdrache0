import type { 人物定義の道具のコマンドの素データ } from '../../../生成/人物定義.ts'

// 場面を消した後に選ぶ場面を決める。選んでいた場面を消したときは同じ番号(末尾を超えるなら末尾)、前の場面を消したときは同じ場面を選び続ける。
function 消した後に選ぶ場面(消す番号: number, 今の番号: number | undefined, 残る数: number): number | undefined {
    if (今の番号 === undefined || 残る数 <= 0) return undefined
    if (今の番号 === 消す番号) return Math.min(消す番号, 残る数 - 1)
    return 今の番号 > 消す番号 ? 今の番号 - 1 : 今の番号
}

// 適用後に選ぶ場面とは、場面を足す・消す・動かすコマンドが適用された後に選ぶ場面の番号のことである。
// 送る直前に、そのときの選択と場面の数から決める(適用された後の素データは、選択が範囲の外になったときに先頭を選び直すため、後からは決められない)。
// 足したら足した場面、動かしたら動かした場面を選ぶ。選ばない(選択を変えない)ときは undefined を返す。
export function 適用後に選ぶ場面(コマンド: 人物定義の道具のコマンドの素データ, 今の番号: number | undefined, 場面の数: number): number | undefined {
    if (コマンド.領域 !== '場面') return undefined
    switch (コマンド.種類) {
        case '場面を足す':
            return コマンド.位置
        case '場面を動かす':
            return コマンド.先の番号
        case '場面を消す':
            return 消した後に選ぶ場面(コマンド.番号, 今の番号, 場面の数 - 1)
        default:
            return undefined
    }
}
