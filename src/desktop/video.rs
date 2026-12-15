//! One reusable GPU render target. The frame callback drives playback. Resizing and control events reuse the last frame.
use super::*;
use eframe::glow::{self, HasContext};
use libmpv2::{
    Mpv,
    render::{OpenGLInitParams, RenderContext, RenderParam, RenderParamApiType, mpv_render_update},
};
use std::{ffi::CString, sync::Arc, time::Duration};

self_cell::self_cell! {
    struct Core {
        owner: Mpv,
        #[covariant]
        dependent: RenderContext,
    }
}

pub struct Video {
    core: Core,
    gl: Arc<glow::Context>,
    target: Option<Target>,
    cache_dir: Option<tempfile::TempDir>,
}
struct Target {
    fb: glow::Framebuffer,
    buffer: glow::Renderbuffer,
    size: [i32; 2],
}

fn target_size(size: Vec2, eco: bool) -> [i32; 2] {
    let factor = if eco {
        (1280. / size.x).min(720. / size.y).min(1.)
    } else {
        1.
    };
    [size.x, size.y].map(|d| (factor * d).round().max(1.) as i32)
}

impl Video {
    pub fn new(cc: &eframe::CreationContext<'_>, muted: bool) -> Result<Self, String> {
        let gl = cc.gl.clone().ok_or("OpenGL indisponible")?;
        let get_proc = cc.get_proc_address.clone().ok_or("OpenGL indisponible")?;
        let mpv = Mpv::with_initializer(|init| {
            for (key, value) in [
                ("vo", "libmpv"),
                ("hwdec", "auto-safe"),
                ("keep-open", "yes"),
                ("video-timing-offset", "0"),
                ("framedrop", "vo"),
                ("cache", "yes"),
                ("cache-secs", "20"),
                ("demuxer-max-bytes", "24MiB"),
                ("demuxer-max-back-bytes", "4MiB"),
                ("cache-pause", "yes"),
                ("cache-pause-initial", "yes"),
                ("cache-pause-wait", "3"),
                ("mute", if muted { "yes" } else { "no" }),
            ] {
                init.set_option(key, value)?;
            }
            Ok(())
        })
        .map_err(|e| e.to_string())?;
        let ctx = cc.egui_ctx.clone();
        let core = Core::try_new(mpv, |mpv| {
            let mut render = mpv.create_render_context([
                RenderParam::ApiType(RenderParamApiType::OpenGl),
                RenderParam::InitParams(OpenGLInitParams {
                    ctx: get_proc,
                    get_proc_address: |get, name| {
                        CString::new(name).map_or(std::ptr::null_mut(), |s| get(&s).cast_mut())
                    },
                }),
            ])?;
            // A nonzero delay requests one egui pass, not its usual pair.
            render.set_update_callback(move || ctx.request_repaint_after(Duration::from_millis(1)));
            Ok::<_, libmpv2::Error>(render)
        })
        .map_err(|e| e.to_string())?;
        Ok(Self {
            core,
            gl,
            target: None,
            cache_dir: None,
        })
    }

    pub fn mpv(&self) -> &Mpv {
        self.core.borrow_owner()
    }

    pub fn load(
        &mut self,
        url: &str,
        eco: bool,
        resume: f64,
        disk_cache: bool,
    ) -> libmpv2::Result<()> {
        // A libmpv embedding may have no default cache directory.
        if disk_cache && self.cache_dir.is_none() {
            // The system temp folder may be a RAM disk. Keep the temporary
            // video data beside the preferences, outside watchlist backups.
            self.cache_dir = watchlist::data_dir()
                .and_then(|dir| {
                    std::fs::create_dir_all(&dir)?;
                    tempfile::Builder::new().prefix("video-").tempdir_in(dir)
                })
                .ok();
        }
        let mpv = self.mpv();
        let enabled = disk_cache
            && self
                .cache_dir
                .as_ref()
                .and_then(|dir| dir.path().to_str())
                .is_some_and(|path| mpv.set_property("demuxer-cache-dir", path).is_ok());
        let on_disk = mpv.set_property("cache-on-disk", enabled).is_ok() && enabled;
        mpv.set_property("cache-secs", if on_disk { 60.0_f64 } else { 20.0 })?;
        // Let FFmpeg handle playlists with separate audio groups.
        mpv.set_property("hls-bitrate", if eco { "min" } else { "max" })?;
        mpv.set_property("scale", if eco { "bilinear" } else { "lanczos" })?;
        mpv.set_property("dscale", if eco { "bilinear" } else { "hermite" })?;
        mpv.set_property("vd-lavc-threads", if eco { "3" } else { "0" })?;
        let start = if resume > 0. {
            format!("{resume:.3}")
        } else {
            "none".to_owned()
        };
        mpv.set_property("start", start.as_str())?;
        mpv.command("loadfile", &[url, "replace"])?;
        mpv.set_property("pause", false)
    }

    pub fn stop(&mut self) {
        let _ = self.mpv().command("stop", &[]);
        // A blit may still be queued in this egui pass. The next pass
        // releases the framebuffer before loading another episode or page.
    }

    pub fn release(&mut self) {
        if let Some(t) = self.target.take() {
            // SAFETY: eframe calls UI and on_exit with this context current.
            unsafe {
                self.gl.delete_framebuffer(t.fb);
                self.gl.delete_renderbuffer(t.buffer);
            }
        }
    }

    fn allocate(&self, size: [i32; 2]) -> Result<Target, String> {
        let gl = &self.gl;
        // SAFETY: all handles are private to the current UI context. Restore
        // the previous bindings before egui paints, including on failure.
        unsafe {
            let fb = gl.create_framebuffer()?;
            let buffer = gl
                .create_renderbuffer()
                .inspect_err(|_| gl.delete_framebuffer(fb))?;
            let old = gl.get_parameter_framebuffer(glow::DRAW_FRAMEBUFFER_BINDING);
            let old_buffer = gl.get_parameter_renderbuffer(glow::RENDERBUFFER_BINDING);
            gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, Some(fb));
            gl.bind_renderbuffer(glow::RENDERBUFFER, Some(buffer));
            gl.renderbuffer_storage(glow::RENDERBUFFER, glow::RGBA8, size[0], size[1]);
            gl.framebuffer_renderbuffer(
                glow::DRAW_FRAMEBUFFER,
                glow::COLOR_ATTACHMENT0,
                glow::RENDERBUFFER,
                Some(buffer),
            );
            let complete =
                gl.check_framebuffer_status(glow::DRAW_FRAMEBUFFER) == glow::FRAMEBUFFER_COMPLETE;
            gl.bind_renderbuffer(glow::RENDERBUFFER, old_buffer);
            gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, old);
            if !complete {
                gl.delete_framebuffer(fb);
                gl.delete_renderbuffer(buffer);
                return Err("Mémoire vidéo insuffisante ou format OpenGL incompatible.".into());
            }
            Ok(Target { fb, buffer, size })
        }
    }

    pub fn paint(&mut self, ui: &Ui, rect: Rect, eco: bool) -> Result<(), String> {
        let size = target_size(rect.size() * ui.ctx().pixels_per_point(), eco);
        let resized = self.target.as_ref().is_none_or(|t| t.size != size);
        if resized {
            self.release();
            self.target = Some(self.allocate(size)?);
        }
        let fb = self.target.as_ref().unwrap().fb;
        let renderer = self.core.borrow_dependent();
        let flags = renderer.update().map_err(|e| e.to_string())?;
        if resized || flags & mpv_render_update::Frame != 0 {
            renderer
                .render::<()>(fb.0.get() as i32, size[0], size[1], true)
                .map_err(|e| e.to_string())?;
        }
        let callback = eframe::egui_glow::CallbackFn::new(move |info, painter| {
            let gl = painter.gl();
            let v = info.viewport_in_pixels();
            // SAFETY: called by egui before the next UI pass, while fb is
            // still live. The active draw framebuffer belongs to egui.
            unsafe {
                let old = gl.get_parameter_framebuffer(glow::READ_FRAMEBUFFER_BINDING);
                gl.bind_framebuffer(glow::READ_FRAMEBUFFER, Some(fb));
                gl.blit_framebuffer(
                    0,
                    0,
                    size[0],
                    size[1],
                    v.left_px,
                    v.from_bottom_px,
                    v.left_px + v.width_px,
                    v.from_bottom_px + v.height_px,
                    glow::COLOR_BUFFER_BIT,
                    glow::LINEAR,
                );
                gl.bind_framebuffer(glow::READ_FRAMEBUFFER, old);
            }
        });
        ui.painter().add(PaintCallback {
            rect,
            callback: Arc::new(callback),
        });
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn eco_bounds_physical_pixels_without_upscaling() {
        assert_eq!(target_size(vec2(3840., 2160.), true), [1280, 720]);
        assert_eq!(target_size(vec2(800., 600.), true), [800, 600]);
        assert_eq!(target_size(vec2(1920., 1080.), false), [1920, 1080]);
        assert_eq!(target_size(vec2(0., 0.), true), [1, 1]);
    }
}
