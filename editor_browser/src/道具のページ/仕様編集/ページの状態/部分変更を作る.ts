import type { 仕様データの素データ, 仕様編集の道具のコマンドの素データ } from '../../../生成/仕様編集.ts'
import { 素データが等しいか } from './素データの等しさ.ts'

type 部分変更のコマンド = Extract<仕様編集の道具のコマンドの素データ, { 部分変更: unknown }>
type 変更 = 部分変更のコマンド['部分変更'][number]
type 経路 = (string | number)[]

// 同じ値は送らない。配列の長さが変わるときは、共通の先頭と末尾を残して差し替える。
export function 部分変更を作る(前: 仕様データの素データ, 後: 仕様データの素データ): 部分変更のコマンド {
    const 部分変更: 変更[] = []
    配列の変更を足す(前, 後, [], 部分変更)
    return { 部分変更 }
}

function 配列の変更を足す(前: readonly unknown[], 後: readonly unknown[], 経路: 経路, 変更の列: 変更[]): void {
    let 開始 = 0
    const 短い長さ = Math.min(前.length, 後.length)
    while (開始 < 短い長さ && 素データが等しいか(前[開始], 後[開始])) 開始++
    let 末尾の共通数 = 0
    while (末尾の共通数 < 短い長さ - 開始 &&
        素データが等しいか(前[前.length - 1 - 末尾の共通数], 後[後.length - 1 - 末尾の共通数])) 末尾の共通数++

    if (前.length !== 後.length) {
        変更の列.push({ 種類: '配列を差し替える', 経路, 開始, 削除数: 前.length - 開始 - 末尾の共通数, 挿入: 後.slice(開始, 後.length - 末尾の共通数) })
        return
    }
    for (let 位置 = 開始; 位置 < 前.length - 末尾の共通数; 位置++) {
        if (入れ物の変更を足す(前[位置], 後[位置], [...経路, 位置], 変更の列)) continue
        if (素データが等しいか(前[位置], 後[位置])) continue
        変更の列.push({ 種類: '配列を差し替える', 経路, 開始: 位置, 削除数: 1, 挿入: [後[位置]] })
    }
}

function 入れ物の変更を足す(前: unknown, 後: unknown, 経路: 経路, 変更の列: 変更[]): boolean {
    if (Array.isArray(前) && Array.isArray(後)) {
        配列の変更を足す(前, 後, 経路, 変更の列)
        return true
    }
    if (!オブジェクトか(前) || !オブジェクトか(後)) return false
    for (const [キー, 値] of Object.entries(前)) {
        if (値 !== undefined && (!Object.hasOwn(後, キー) || 後[キー] === undefined)) 変更の列.push({ 種類: '欄を消す', 経路, キー })
    }
    for (const [キー, 値] of Object.entries(後)) {
        const 元の値 = Object.hasOwn(前, キー) ? 前[キー] : undefined
        if (値 === undefined || 素データが等しいか(元の値, 値)) continue
        if (!入れ物の変更を足す(元の値, 値, [...経路, キー], 変更の列)) 変更の列.push({ 種類: '欄を置く', 経路, キー, 値 })
    }
    return true
}

function オブジェクトか(値: unknown): 値 is Record<string, unknown> {
    return typeof 値 === 'object' && 値 !== null && !Array.isArray(値)
}
