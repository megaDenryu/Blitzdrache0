import type { キー組み合わせ } from '../ページの状態/index.ts'

export type 組み合わせを読めるキー = Pick<KeyboardEvent, 'key' | 'ctrlKey' | 'shiftKey' | 'altKey'>

const 修飾キーの名前: readonly string[] = ['Control', 'Shift', 'Alt', 'Meta']

// 押されたキーから組み合わせを読むとは、キーボードの出来事を、キー割り当て表が持つキー組み合わせへ読み替えることである。
// 修飾キー単独の押し下げは組み合わせにならないため undefined を返す。英字は小文字へそろえる(Shift を押すと大文字で届くため)。
export function 押されたキーから組み合わせを読む(キー: 組み合わせを読めるキー): キー組み合わせ | undefined {
    if (修飾キーの名前.includes(キー.key)) return undefined
    return { ctrl: キー.ctrlKey, shift: キー.shiftKey, alt: キー.altKey, キー: キー.key.length === 1 ? キー.key.toLowerCase() : キー.key }
}
