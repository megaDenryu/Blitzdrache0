import type { キー組み合わせ } from '../ページの状態/index.ts'

export function 同じキー組み合わせか(甲: キー組み合わせ, 乙: キー組み合わせ): boolean {
    return 甲.ctrl === 乙.ctrl && 甲.shift === 乙.shift && 甲.alt === 乙.alt && 甲.キー === 乙.キー
}

// キー組み合わせを文字にするとは、割り当ての表とキー入力待ちの表示に出す、「Ctrl+Shift+K」のような文を作ることである。
export function キー組み合わせを文字にする(組み合わせ: キー組み合わせ): string {
    const 部品List: string[] = []
    if (組み合わせ.ctrl) 部品List.push('Ctrl')
    if (組み合わせ.shift) 部品List.push('Shift')
    if (組み合わせ.alt) 部品List.push('Alt')
    部品List.push(主キーの表示名(組み合わせ.キー))
    return 部品List.join('+')
}

function 主キーの表示名(キー: string): string {
    switch (キー) {
        case ' ':
            return 'Space'
        case 'ArrowUp':
            return '上矢印'
        case 'ArrowDown':
            return '下矢印'
        case 'ArrowLeft':
            return '左矢印'
        case 'ArrowRight':
            return '右矢印'
        default:
            return キー.length === 1 ? キー.toUpperCase() : キー
    }
}
