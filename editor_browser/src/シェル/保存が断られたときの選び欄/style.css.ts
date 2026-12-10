import { style } from '@vanilla-extract/css'
import { 見た目 } from '../道具のページの契約/共通の見た目.css.ts'

export const 選び欄のクラス = style({
    display: 'flex',
    flexDirection: 'column',
    gap: '8px',
    padding: `10px ${見た目.寸法.余白}`,
    backgroundColor: 見た目.色.注意の面,
    color: 見た目.色.注意の文字,
    fontSize: 見た目.文字.小さい,
})

export const 見出しのクラス = style({ fontWeight: 'bold' })

export const 行のクラス = style({ display: 'flex', flexWrap: 'wrap', alignItems: 'center', gap: '8px' })

// 説明は、ボタンの右に出し、幅が足りないときは下へ折り返す。
export const 説明のクラス = style({ flex: '1 1 16em', minWidth: 0 })
