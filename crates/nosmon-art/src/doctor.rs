//! The doctor's portrait: a fixed SVG of a wise ostrich (round glasses,
//! mortarboard, white coat, a nosmon egg in the pocket).

pub fn doctor_svg() -> String {
    r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256">
<rect width="256" height="256" fill="#d8ecf5"/>
<circle cx="128" cy="128" r="118" fill="#eaf6fb"/>
<path d="M28 256 C34 206 70 184 104 180 L152 180 C186 184 222 206 228 256 Z" fill="#fbfbf8" stroke="#9fb3bf" stroke-width="3"/>
<path d="M104 180 L92 256 M152 180 L164 256" stroke="#9fb3bf" stroke-width="3" fill="none"/>
<path d="M96 188 C84 200 78 214 80 230 M160 188 C172 200 178 214 176 230" stroke="#3b3b44" stroke-width="0" fill="none"/>
<path d="M104 182 C98 196 96 210 98 222 L116 214 Z M152 182 C158 196 160 210 158 222 L140 214 Z" fill="#3b3b44"/>
<rect x="166" y="214" width="36" height="26" rx="4" fill="#eef3f6" stroke="#9fb3bf" stroke-width="2"/>
<ellipse cx="184" cy="210" rx="11" ry="14" fill="#f6e7b8" stroke="#c9a85a" stroke-width="2"/>
<path d="M176 208 l5 4 l4 -5 l5 5" stroke="#c9a85a" stroke-width="2" fill="none"/>
<path d="M114 196 C112 160 118 128 120 104 L140 104 C140 128 144 160 142 196 Z" fill="#f1c9b8"/>
<path d="M118 150 C124 152 134 152 140 150 M117 170 C124 172 134 172 141 170" stroke="#dcae9c" stroke-width="2" fill="none"/>
<ellipse cx="132" cy="86" rx="36" ry="32" fill="#f4d3c4"/>
<path d="M104 70 C108 52 128 46 140 50 C134 54 132 58 134 62 C142 52 156 54 162 62 C152 62 148 66 148 70 Z" fill="#7d7780"/>
<path d="M156 88 C176 84 198 88 206 94 C198 102 176 104 158 100 Z" fill="#e7b46a" stroke="#c48d44" stroke-width="2"/>
<path d="M160 95 C178 95 194 95 204 94" stroke="#c48d44" stroke-width="2" fill="none"/>
<circle cx="124" cy="82" r="15" fill="#ffffff" fill-opacity="0.6" stroke="#3f3f4c" stroke-width="3.5"/>
<circle cx="150" cy="82" r="11" fill="#ffffff" fill-opacity="0.6" stroke="#3f3f4c" stroke-width="3.5"/>
<path d="M139 82 L139 82" stroke="#3f3f4c" stroke-width="3.5"/>
<path d="M109 80 C104 78 100 78 98 80" stroke="#3f3f4c" stroke-width="3" fill="none"/>
<circle cx="126" cy="83" r="5.5" fill="#2c2a33"/>
<circle cx="151" cy="83" r="4.5" fill="#2c2a33"/>
<circle cx="128" cy="81" r="1.8" fill="#ffffff"/>
<circle cx="152.5" cy="81.5" r="1.5" fill="#ffffff"/>
<path d="M114 70 C120 66 130 66 134 70 M144 72 C148 69 154 69 158 72" stroke="#5b5660" stroke-width="2.5" stroke-linecap="round" fill="none"/>
<ellipse cx="118" cy="100" rx="7" ry="4" fill="#ef9f98" fill-opacity="0.55"/>
<g transform="translate(36 18)">
<path d="M64 24 L96 12 L128 24 L96 36 Z" fill="#33323c"/>
<path d="M78 30 L78 42 C86 48 106 48 114 42 L114 30" fill="#33323c"/>
<path d="M96 24 L66 34 L66 50" stroke="#e6b94a" stroke-width="3" fill="none"/>
<circle cx="66" cy="52" r="4" fill="#e6b94a"/>
</g>
</svg>"##
        .to_owned()
}

#[cfg(test)]
mod tests {
    #[test]
    fn doctor_renders() {
        let png = crate::png::render_png(&super::doctor_svg(), 512).unwrap();
        assert!(png.len() > 1000);
    }
}
