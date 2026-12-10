import { style } from '@vanilla-extract/css'
import { 見た目 } from '../道具のページの契約/共通の見た目.css.ts'

const 区切りの線 = `1px solid ${見た目.色.線}`

export const 画面のクラス = style({ display: 'flex', flexDirection: 'column', height: '100dvh' })

export const 広い画面のクラス = style({ display: 'flex', flex: '1 1 0', minHeight: 0 })

// 左の列は縦に伸ばし、エクスプローラーに縦を使い切らせる。スクロールするのはエクスプローラーの木の領域だけで、この列は自分ではスクロールしない。
export const 広い画面の左のクラス = style({
    display: 'flex',
    flexDirection: 'column',
    flex: '0 0 auto',
    width: '280px',
    minHeight: 0,
    backgroundColor: 見た目.色.面,
    borderRight: 区切りの線,
})

export const 広い画面の右のクラス = style({ display: 'flex', flexDirection: 'column', flex: '1 1 0', minWidth: 0 })

export const 広い画面の見出しのクラス = style({
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'space-between',
    gap: '8px',
    padding: '4px 8px',
    backgroundColor: 見た目.色.面,
    borderBottom: 区切りの線,
})

export const 狭い画面のクラス = style({ display: 'flex', flexDirection: 'column', flex: '1 1 0', minHeight: 0 })

export const 上部バーのクラス = style({
    display: 'flex',
    flexWrap: 'wrap',
    alignItems: 'center',
    gap: '8px',
    padding: '4px 8px',
    backgroundColor: 見た目.色.面,
    borderBottom: 区切りの線,
})

export const ファイル名の表示のクラス = style({
    flex: '1 1 6em',
    minWidth: '6em',
    overflow: 'hidden',
    textOverflow: 'ellipsis',
    whiteSpace: 'nowrap',
    fontWeight: 'bold',
})
