import { 同じキー組み合わせか } from '../キー入力/キー組み合わせ.ts'
import type { キー割り当て表 } from '../ページの状態/index.ts'
import { 既定のキー割り当て } from './既定のキー割り当て.ts'
import { キー割り当ての表を復元する } from './キー割り当ての復元.ts'
import { ショートカット操作の一覧 } from './ショートカット操作の一覧.ts'

// キー割り当ての控えとは、キー割り当て表をこの端末のブラウザへ残したもののことである。キー割り当ては、この端末の利用者の好みであり、物語帳とは別に持つ。
// 文字列の読み書きと、既定との比較と、復元の呼び出しをここへまとめ、ほかの部品は表だけを扱う。
const 保管の鍵 = '物語編集のキー割り当て'

// 端末に控えが無いか、読めないときは undefined を返す(ページの状態の見せ方が undefined を既定のままとして扱う)。
export function 端末のキー割り当てを読む(): キー割り当て表 | undefined {
    try {
        const 本文 = localStorage.getItem(保管の鍵)
        if (本文 === null) return undefined
        const 解いた: unknown = JSON.parse(本文)
        return キー割り当ての表を復元する(解いた)
    } catch {
        return undefined
    }
}

// 既定と同じ表は書かずに、控えを消す。既定のままの表を書くと、その時点の既定がこの端末に凍り付き、後から既定を改めても反映されなくなるためである。
export function 端末のキー割り当てを更新する(表: キー割り当て表 | undefined): void {
    try {
        if (表 === undefined || 既定と同じか(表)) {
            localStorage.removeItem(保管の鍵)
            return
        }
        localStorage.setItem(保管の鍵, JSON.stringify(表))
    } catch {
        // localStorage が使えない端末では、キー割り当てを端末に残せないだけで、編集は続けられる。
    }
}

function 既定と同じか(表: キー割り当て表): boolean {
    return ショートカット操作の一覧.every((説明) => 同じキー組み合わせか(表[説明.操作], 既定のキー割り当て[説明.操作]))
}
