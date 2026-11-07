import { style } from '@vanilla-extract/css'
import { 見た目 } from '../道具のページの契約/共通の見た目.css.ts'

export const ファイルの領域のクラス = style({
    display: 'flex',
    flexDirection: 'column',
    flex: '1 1 0',
    minHeight: 0,
    minWidth: 0,
    overflow: 'auto',
    padding: 見た目.寸法.余白,
})

export const 案内のクラス = style({ color: 見た目.色.弱い文字, lineHeight: 1.6 })
