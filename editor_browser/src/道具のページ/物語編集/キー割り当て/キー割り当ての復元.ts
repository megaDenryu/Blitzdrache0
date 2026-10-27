import type { キー割り当て表, キー組み合わせ, ショートカットの操作 } from '../ページの状態/index.ts'
import { 既定のキー割り当て } from './既定のキー割り当て.ts'

// キー割り当ての表を復元するとは、端末に残した文字列を JSON として解いた値(unknown)から、キー割り当て表を作ることである。
// 操作ごとに形が正しい項目だけを採り、無いか壊れている項目は既定の割り当てにする。操作を後から足しても、古い控えを読めば、足した操作は既定で埋まる。
export function キー割り当ての表を復元する(控え: unknown): キー割り当て表 {
    return {
        場面区切りを入れる: 組み合わせを読む(控え, '場面区切りを入れる') ?? 既定のキー割り当て.場面区切りを入れる,
        ブロックの種類を切り替える: 組み合わせを読む(控え, 'ブロックの種類を切り替える') ?? 既定のキー割り当て.ブロックの種類を切り替える,
        ブロックを消す: 組み合わせを読む(控え, 'ブロックを消す') ?? 既定のキー割り当て.ブロックを消す,
        章を足す: 組み合わせを読む(控え, '章を足す') ?? 既定のキー割り当て.章を足す,
        前の章へ移る: 組み合わせを読む(控え, '前の章へ移る') ?? 既定のキー割り当て.前の章へ移る,
        次の章へ移る: 組み合わせを読む(控え, '次の章へ移る') ?? 既定のキー割り当て.次の章へ移る,
    }
}

function 組み合わせを読む(控え: unknown, 操作: ショートカットの操作): キー組み合わせ | undefined {
    const 項目 = 項目を読む(控え, 操作)
    const ctrl = 項目を読む(項目, 'ctrl')
    const shift = 項目を読む(項目, 'shift')
    const alt = 項目を読む(項目, 'alt')
    const キー = 項目を読む(項目, 'キー')
    if (typeof ctrl !== 'boolean' || typeof shift !== 'boolean' || typeof alt !== 'boolean') return undefined
    if (typeof キー !== 'string' || キー.length === 0) return undefined
    return { ctrl, shift, alt, キー }
}

function 項目を読む(値: unknown, 名前: string): unknown {
    return typeof 値 === 'object' && 値 !== null ? Reflect.get(値, 名前) : undefined
}
