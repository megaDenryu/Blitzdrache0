import { style } from '@vanilla-extract/css'
import { 見た目 } from '../道具のページの契約/共通の見た目.css.ts'

// エクスプローラーは、左の列か引き出しの縦を使い切る。操作欄・場所・フォームは固定し、木の領域だけが縦の残りを埋めてスクロールする。
// 画面が低すぎて固定の部分だけで縦が埋まるときだけ、最後の手段としてエクスプローラー全体がスクロールする。
export const エクスプローラーのクラス = style({
    display: 'flex',
    flexDirection: 'column',
    gap: '12px',
    flex: '1 1 0',
    minHeight: 0,
    overflowY: 'auto',
    padding: 見た目.寸法.余白,
})

export const 小見出しのクラス = style({
    fontSize: 見た目.文字.小さい,
    fontWeight: 'bold',
    color: 見た目.色.弱い文字,
})

export const フォームのクラス = style({ display: 'flex', flexDirection: 'column', gap: '8px' })

export const 場所のクラス = style({ fontSize: 見た目.文字.小さい, wordBreak: 'break-all' })

export const 操作欄のクラス = style({ display: 'flex', flexDirection: 'column', gap: '8px' })

export const 絞り込みの行のクラス = style({ display: 'flex', gap: '8px' })

export const 絞り込み入力のクラス = style({ flex: '1 1 0', minWidth: 0 })

export const 案内のクラス = style({ fontSize: 見た目.文字.小さい, color: 見た目.色.弱い文字, lineHeight: 1.6 })
