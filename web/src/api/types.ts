export type Quality = '1080p' | '720p' | '480p'
export type Orientation = 'original' | 'landscape' | 'portrait'
export type Profile = { quality: Quality; orientation: Orientation }

export type Video = Profile & {
  id: number
  title: string
  status: 'uploading' | 'downloading' | 'queued' | 'processing' | 'ready' | 'failed'
  upload_size: number
  size: number | null
  duration: number | null
  width: number | null
  height: number | null
  error: string | null
  /** Failed, but the upload was kept, so it can be tried again. */
  can_retry: boolean
  /** From 0 to 1 while being converted. */
  progress: number | null
}

export type Stream = {
  id: number
  title: string
  video_id: number
  video_title: string
  rtmp_url: string
  loop_video: boolean
  desired: 'stopped' | 'scheduled' | 'live'
  start_at: number | null
  end_at: number | null
  runtime: null | {
    state: 'connecting' | 'live' | 'retrying' | 'stopping'
    since: number
    reconnects: number
    last_error: string | null
  }
}

export type AuthStatus = { needs_setup: boolean; logged_in: boolean; version: string }
export type Sample = { at: number; cpu: number; memory: number }
export type System = { disk_free: number; disk_total: number; load: Sample[] }
