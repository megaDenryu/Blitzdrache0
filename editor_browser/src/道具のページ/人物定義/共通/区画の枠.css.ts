import { globalStyle, style } from '@vanilla-extract/css'
import { 見た目 } from '../../../シェル/道具のページの契約/共通の見た目.css.ts'

// 区画の枠とは、人物定義のページの各区画(進行の表・場面の一覧・場面の設定・会話の列・警告の一覧・知らない区切りの一覧・人物の欄の区画)を囲む枠のことである。
// 区画の枠の見た目(余白・線・角丸・面の色)は、ここだけが持つ。
export const 区画の枠のクラス = style({
    display: 'flex',
    flexDirection: 'column',
    gap: '8px',
    minWidth: 0,
    padding: '8px',
    border: `1px solid ${見た目.色.線}`,
    borderRadius: 見た目.寸法.角丸,
    backgroundColor: 見た目.色.面,
})

globalStyle(`${区画の枠のクラス}[hidden]`, { display: 'none' })
