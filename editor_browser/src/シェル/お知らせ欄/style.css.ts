import { style } from '@vanilla-extract/css'
import { 見た目 } from '../道具のページの契約/共通の見た目.css.ts'

export const 知らせの帯のクラス = style({
    padding: `10px ${見た目.寸法.余白}`,
    backgroundColor: 見た目.色.注意の面,
    color: 見た目.色.注意の文字,
    fontSize: 見た目.文字.小さい,
    cursor: 'pointer',
})
