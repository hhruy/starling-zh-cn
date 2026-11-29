--- a/crates/horizon-client/src/android_control_theme.rs
+++ b/crates/horizon-client/src/android_control_theme.rs
@@ -138,6 +138,8 @@
 
 struct Fonts {
     faces: [FontRef<'static>; 4],
+    /// 中文字形回退：Geist 只有拉丁字形，界面里的中文靠这套字体画。
+    cjk: Option<FontRef<'static>>,
 }
 impl Fonts {
     fn load() -> Self {
@@ -149,21 +151,37 @@
                 f(horizon_theme::fonts::GEIST_SEMIBOLD),
                 f(horizon_theme::fonts::GEIST_MONO),
             ],
+            cjk: FontRef::try_from_slice(include_bytes!(
+                "../assets/fonts/NotoSansSC-Regular-subset.otf"
+            ))
+            .ok(),
         }
     }
     fn face(&self, f: Face) -> &FontRef<'static> {
         &self.faces[f as usize]
     }
+    /// 画这个字符该用哪套字体，以及它的字形是否来自中文回退字体。
+    fn pick(&self, f: Face, ch: char) -> (&FontRef<'static>, bool) {
+        let face = self.face(f);
+        if let Some(cjk) = &self.cjk {
+            if face.glyph_id(ch).0 == 0 && cjk.glyph_id(ch).0 != 0 {
+                return (cjk, true);
+            }
+        }
+        (face, false)
+    }
     /// The ab_glyph scale for an em size in pixels.
     fn scale(&self, f: Face, px: f32) -> PxScale {
-        let font = self.face(f);
+        Self::scale_of(self.face(f), px)
+    }
+    fn scale_of(font: &FontRef<'static>, px: f32) -> PxScale {
         let upem = font.units_per_em().unwrap_or(1000.0);
         PxScale::from(px * font.height_unscaled() / upem)
     }
 }
 #[derive(Clone, Copy, PartialEq, Eq, Hash)]
 enum Key {
-    Glyph(Face, u16, u16),
+    Glyph(Face, bool, u16, u16),
     /// A quarter disc (`0`) or a quarter ring of `(radius_px, thickness_px)`.
     Corner(u16, u16),
     /// A supersampled vector icon at this pixel size.
@@ -585,15 +603,26 @@
             h,
         })
     }
-    fn glyph(&mut self, atlas: &HudAtlas, face: Face, id: ab_glyph::GlyphId, px: f32) -> Cached {
+    fn glyph(
+        &mut self,
+        atlas: &HudAtlas,
+        face: Face,
+        cjk: bool,
+        id: ab_glyph::GlyphId,
+        px: f32,
+    ) -> Cached {
         let size = (px * 4.0).round() as u16;
-        let key = Key::Glyph(face, id.0, size);
+        let key = Key::Glyph(face, cjk, id.0, size);
         if let Some(c) = self.entries.get(&key) {
             return *c;
         }
-        let scale = self.fonts.scale(face, f32::from(size) / 4.0);
+        let font = match (&self.fonts.cjk, cjk) {
+            (Some(cjk), true) => cjk,
+            _ => self.fonts.face(face),
+        };
+        let scale = Fonts::scale_of(font, f32::from(size) / 4.0);
         let glyph = id.with_scale_and_position(scale, ab_glyph::point(0.0, 0.0));
-        let made = match self.fonts.face(face).outline_glyph(glyph) {
+        let made = match font.outline_glyph(glyph) {
             Some(outline) => {
                 let b = outline.px_bounds();
                 let (w, h) = (b.width() as u32, b.height() as u32);
@@ -833,30 +862,50 @@
     }
 
     pub fn fit_text(&self, face: Face, size: f32, text: &str, width: f32) -> String {
+        let text = crate::launcher_i18n::localize(text);
         if text.is_empty() || width <= 0.0 {
             return String::new();
         }
         let px = (size * self.density * 4.0).round() / 4.0;
         let max_px = width * self.density;
         with_cache(self.atlas, |cache| {
-            let font = cache.fonts.face(face);
-            let scaled = font.as_scaled(cache.fonts.scale(face, px));
+            let fonts = &cache.fonts;
+            // 截断要按实际画出来的字体量：汉字走回退字体，跨字体不做字偶距。
             let mut total = 0.0;
-            let mut prev = None;
+            let mut prev: Option<(bool, ab_glyph::GlyphId)> = None;
             for ch in text.chars() {
+                let (font, cjk) = fonts.pick(face, ch);
+                let scaled = font.as_scaled(Fonts::scale_of(font, px));
                 let id = font.glyph_id(ch);
-                if let Some(p) = prev {
-                    total += scaled.kern(p, id);
+                if let Some((prev_cjk, p)) = prev {
+                    if prev_cjk == cjk {
+                        total += scaled.kern(p, id);
+                    }
                 }
                 total += scaled.h_advance(id);
-                prev = Some(id);
+                prev = Some((cjk, id));
             }
             if total <= max_px {
                 return text.to_owned();
             }
             crate::android_control_text::fit(text, max_px, |previous, ch| {
+                let (font, cjk) = fonts.pick(face, ch);
+                let scaled = font.as_scaled(Fonts::scale_of(font, px));
                 let id = font.glyph_id(ch);
-                previous.map_or(0.0, |p| scaled.kern(font.glyph_id(p), id)) + scaled.h_advance(id)
+                let kern = match previous {
+                    Some(p) => {
+                        let (prev_font, prev_cjk) = fonts.pick(face, p);
+                        if prev_cjk == cjk {
+                            prev_font
+                                .as_scaled(Fonts::scale_of(prev_font, px))
+                                .kern(prev_font.glyph_id(p), id)
+                        } else {
+                            0.0
+                        }
+                    }
+                    None => 0.0,
+                };
+                kern + scaled.h_advance(id)
             })
         })
     }
@@ -1337,19 +1386,23 @@
     // ---- text ----
     /// The advance of `text` in dp.
     pub fn measure(&self, face: Face, size: f32, text: &str) -> f32 {
+        let text = crate::launcher_i18n::localize(text);
         let px = (size * self.density * 4.0).round() / 4.0;
         with_cache(self.atlas, |c| {
-            let font = c.fonts.face(face);
-            let scaled = font.as_scaled(c.fonts.scale(face, px));
             let mut w = 0.0;
-            let mut prev = None;
+            // 不同字体（拉丁/中文回退）不能跨字体做字偶距，换了字体就断开。
+            let mut prev: Option<(bool, ab_glyph::GlyphId)> = None;
             for ch in text.chars() {
+                let (font, cjk) = c.fonts.pick(face, ch);
+                let scaled = font.as_scaled(Fonts::scale_of(font, px));
                 let id = font.glyph_id(ch);
-                if let Some(p) = prev {
-                    w += scaled.kern(p, id);
+                if let Some((prev_cjk, p)) = prev {
+                    if prev_cjk == cjk {
+                        w += scaled.kern(p, id);
+                    }
                 }
                 w += scaled.h_advance(id);
-                prev = Some(id);
+                prev = Some((cjk, id));
             }
             w / self.density
         })
@@ -1367,6 +1420,7 @@
         color: u32,
         text: &str,
     ) -> f32 {
+        let text = crate::launcher_i18n::localize(text);
         let px = (size * self.density * 4.0).round() / 4.0;
         let real = color >> 24 != 0;
         let (x0, y0) = (self.px_x(x), self.px_y(y));
@@ -1379,30 +1433,34 @@
         let mut quads = with_cache(atlas, |c| std::mem::take(&mut c.glyph_scratch));
         quads.clear();
         let width = with_cache(atlas, |c| {
-            let scale = c.fonts.scale(face, px);
             let (ascent, descent) = {
-                let f = c.fonts.face(face).as_scaled(scale);
+                let f = c.fonts.face(face).as_scaled(c.fonts.scale(face, px));
                 (f.ascent(), f.descent())
             };
             let baseline = y0 + ((box_px - (ascent - descent)) / 2.0 + ascent).round();
             let mut pen = x0;
-            let mut prev = None;
+            // 不同字体（拉丁/中文回退）不能跨字体做字偶距，换了字体就断开。
+            let mut prev: Option<(bool, ab_glyph::GlyphId)> = None;
             for ch in text.chars() {
-                let (id, advance, kern) = {
-                    let font = c.fonts.face(face);
+                let (id, advance, kern, cjk) = {
+                    let (font, cjk) = c.fonts.pick(face, ch);
+                    let f = font.as_scaled(Fonts::scale_of(font, px));
                     let id = font.glyph_id(ch);
-                    let f = font.as_scaled(scale);
-                    (id, f.h_advance(id), prev.map_or(0.0, |p| f.kern(p, id)))
+                    let kern = match prev {
+                        Some((prev_cjk, p)) if prev_cjk == cjk => f.kern(p, id),
+                        _ => 0.0,
+                    };
+                    (id, f.h_advance(id), kern, cjk)
                 };
                 pen += kern;
                 if real && !ch.is_whitespace() {
-                    let g = c.glyph(atlas, face, id, px);
+                    let g = c.glyph(atlas, face, cjk, id, px);
                     if let Some(rect) = g.rect {
                         quads.push(((pen + g.left).round(), baseline + g.top, rect));
                     }
                 }
                 pen += advance;
-                prev = Some(id);
+                prev = Some((cjk, id));
             }
             (pen - x0) / density
         });
@@ -2704,7 +2762,7 @@
             let glyph = cache.fonts.face(Face::Regular).glyph_id('A');
             assert!(
                 cache
-                    .glyph(&atlas, Face::Regular, glyph, 16.0)
+                    .glyph(&atlas, Face::Regular, false, glyph, 16.0)
                     .rect
                     .is_some()
             );
