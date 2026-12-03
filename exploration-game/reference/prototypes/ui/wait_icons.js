// Wait icons, reference set (validated by the user 27 Nov). FW2/FW3.
// Render method: 48x48 viewBox, fill none, stroke = interface colour C (default amber #E8A33B), secondary details in D (#8a6224),
// stroke-width 2, round caps and joins. Animation = CSS keyframes below on inner groups (1-6 s loops). Moment layers added on top (night, rain, snow, wind).
// Production: export each entry as an SVG symbol with its keyframes; interface colour substituted at runtime; mods may replace the set (FW3).
export const KEYFRAMES = `
@keyframes rise{0%{transform:scaleY(.15)}55%,100%{transform:scaleY(1)}}
@keyframes up{0%{opacity:0;transform:translateY(4px)}40%{opacity:1}100%{opacity:0;transform:translateY(-8px)}}
@keyframes bob{0%,100%{transform:translateY(0)}50%{transform:translateY(3px)}}
@keyframes dn{0%{transform:translateY(-5px);opacity:0}30%{opacity:1}100%{transform:translateY(12px);opacity:0}}
@keyframes sw{0%,100%{transform:translateX(-6px)}50%{transform:translateX(6px)}}
@keyframes wv{0%{transform:translateX(0)}100%{transform:translateX(-8px)}}
@keyframes br{0%,100%{transform:scale(1)}50%{transform:scale(1.07)}}
@keyframes wr{0%,100%{transform:translate(0,0)}33%{transform:translate(4px,1px)}66%{transform:translate(8px,0)}}
@keyframes fy{0%,100%{transform:translateX(-7px)}50%{transform:translateX(7px)}}
@keyframes fl{0%,100%{transform:scaleY(1)}50%{transform:scaleY(1.25)}}
@keyframes rot{0%,100%{transform:rotate(-12deg)}50%{transform:rotate(12deg)}}
@keyframes sway{0%,100%{transform:rotate(-6deg)}50%{transform:rotate(6deg)}}
@keyframes spin{to{transform:rotate(360deg)}}
@keyframes shut{0%,80%,100%{transform:scaleY(1)}88%{transform:scaleY(.15)}}
@keyframes fl2{0%,100%{transform:translateY(0)}50%{transform:translateY(-4px)}}
@keyframes grow{0%,100%{transform:scale(.85)}50%{transform:scale(1.05)}}
@keyframes gey{0%,60%,100%{transform:scaleY(.2)}75%{transform:scaleY(1)}}
@keyframes spiral{from{stroke-dashoffset:0}to{stroke-dashoffset:-150}}
@keyframes chop{0%,100%{transform:rotate(-25deg)}45%,55%{transform:rotate(10deg)}}
@keyframes ring{0%{r:1;opacity:0}20%{opacity:1}80%,100%{r:9;opacity:1}}
@keyframes kick{0%,100%{transform:translateX(0)}50%{transform:translateX(-3px)}}`;
const D='#8a6224';
export const ICONS = {
make_camp:`<path d="M6 38h36"/><g style="transform-origin:24px 38px;animation:rise 2s ease-out infinite"><path d="M10 38L24 14L38 38"/><path d="M24 14v24" stroke="${D}"/></g>`,
cook:`<path d="M12 24h24v8a8 8 0 0 1-8 8h-8a8 8 0 0 1-8-8z"/><path d="M8 24h4M36 24h4"/><g stroke="${D}"><path d="M18 19q2-3 0-6" style="animation:up 1.6s infinite"/><path d="M24 19q2-3 0-6" style="animation:up 1.6s .5s infinite"/><path d="M30 19q2-3 0-6" style="animation:up 1.6s 1s infinite"/></g>`,
boil_water:`<rect x="14" y="18" width="20" height="20" rx="4"/><path d="M34 22a4 4 0 0 1 0 8"/><g fill="${D}" stroke="none"><circle cx="20" cy="30" r="1.5" style="animation:up 1s infinite"/><circle cx="26" cy="32" r="1.5" style="animation:up 1s .3s infinite"/><circle cx="29" cy="28" r="1.5" style="animation:up 1s .6s infinite"/></g>`,
collect_wood:`<path d="M8 38h32" stroke="${D}"/><g style="animation:bob 1.4s infinite"><path d="M12 32l22-8M14 26l20 6"/></g>`,
fire:`<path d="M10 40l28-6M10 34l28 6" stroke="${D}"/><g style="transform-origin:24px 34px;animation:fl .6s infinite"><path d="M24 34c-6 0-7-6-3-10c0 3 2 4 3 4c-1-5 2-9 5-11c-1 4 3 7 3 11c0 4-3 6-8 6z"/></g>`,
rig:`<path d="M6 8h36" stroke="${D}"/><circle cx="24" cy="12" r="3"/><path d="M24 15v26" stroke-dasharray="3 3" style="animation:dn 2s linear infinite"/>`,
cross_river:`<path d="M20 8v14M28 8v14" style="animation:bob 1.2s infinite"/><g style="animation:wv 1.2s linear infinite"><path d="M2 28q4-3 8 0t8 0t8 0t8 0t8 0t8 0" stroke="${D}"/><path d="M2 36q4-3 8 0t8 0t8 0t8 0t8 0t8 0"/></g>`,
swim:`<circle cx="20" cy="22" r="4"/><path d="M24 26q6 2 14 0" style="animation:kick .8s ease-in-out infinite"/><g style="animation:wv 1.4s linear infinite"><path d="M2 30q4-3 8 0t8 0t8 0t8 0t8 0t8 0"/></g><g stroke="${D}" style="animation:wv 2s linear infinite"><path d="M2 38q4-3 8 0t8 0t8 0t8 0t8 0t8 0"/></g>`,
paddle:`<g style="transform-origin:24px 30px;animation:sway 2s ease-in-out infinite"><path d="M10 30h28a10 10 0 0 1-8 7H18a10 10 0 0 1-8-7z"/></g><g style="transform-origin:24px 26px;animation:rot 1.6s ease-in-out infinite"><path d="M10 16l28 20"/><ellipse cx="9" cy="15" rx="3.5" ry="2" transform="rotate(35 9 15)"/><ellipse cx="39" cy="37" rx="3.5" ry="2" transform="rotate(35 39 37)"/></g><g stroke="${D}" style="animation:wv 1.6s linear infinite"><path d="M2 42q4-2 8 0t8 0t8 0t8 0t8 0t8 0"/></g>`,
analyse:`<path d="M6 40h36M10 34h10M26 32h12" stroke="${D}"/><g style="animation:sw 2.4s ease-in-out infinite"><circle cx="22" cy="20" r="8"/><path d="M28 26l6 6"/></g>`,
observe:`<g style="animation:sw 3s ease-in-out infinite"><circle cx="16" cy="24" r="6"/><circle cx="32" cy="24" r="6"/><path d="M22 22h4"/></g>`,
sleep:`<path d="M30 8a12 12 0 1 0 10 18a10 10 0 0 1-10-18z" style="transform-origin:28px 20px;animation:br 4s ease-in-out infinite"/><path d="M6 40h26" stroke="${D}"/>`,
repair:`<rect x="10" y="16" width="28" height="18" rx="3"/><g style="animation:wr 1.6s infinite"><path d="M14 28q4-6 8 0t8 0"/></g>`,
craft:`<path d="M10 38l16-16"/><path d="M26 22l6-6a3 3 0 0 1 4 4l-6 6z"/><g stroke="${D}" style="animation:bob 1s infinite"><path d="M12 22h8M14 26h8"/></g>`,
fish:`<path d="M6 6q20 0 28 20" stroke="${D}"/><g style="animation:bob 1.6s ease-in-out infinite"><path d="M34 26v6"/><circle cx="34" cy="34" r="2.5"/></g><path d="M2 38q5-3 10 0t10 0t10 0t10 0" stroke="${D}"/>`,
set_snare:`<path d="M6 40h36" stroke="${D}"/><path d="M12 40V12"/><g style="transform-origin:12px 12px;animation:sway 2s ease-in-out infinite"><path d="M12 12q10 0 16 10"/><path d="M28 22v4"/><circle cx="28" cy="31" r="5"/></g>`,
dig:`<path d="M6 38h36" stroke="${D}"/><g style="transform-origin:28px 30px;animation:rot 1.2s infinite"><path d="M20 10l10 18"/><path d="M26 28q8 2 6 8q-6 2-8-4z"/></g>`,
fossil_dig:`<rect x="6" y="28" width="36" height="12" rx="3" stroke="${D}"/><path d="M14 34q3-3 6 0t6 0"/><g style="animation:sw 1s infinite"><path d="M26 10v12"/><path d="M23 22h6l-1 4h-4z"/></g>`,
write_journal:`<rect x="8" y="8" width="30" height="34" rx="3"/><path d="M12 16h18M12 22h18M12 28h10" stroke="${D}"/><g style="animation:wr 1.6s ease-in-out infinite"><path d="M13 36l9-9l3 3l-9 9z"/></g>`,
photograph:`<rect x="8" y="16" width="32" height="22" rx="4"/><path d="M18 16l2-4h8l2 4"/><g style="transform-origin:24px 27px;animation:shut 2s infinite"><circle cx="24" cy="27" r="6"/></g>`,
wait_weather:`<g style="animation:fy 6s ease-in-out infinite"><path d="M12 28a7 7 0 0 1 2-13a9 9 0 0 1 17 2a6 6 0 0 1 3 11z"/></g><path d="M6 38h36" stroke="${D}"/>`,
ferry_bags:`<path d="M4 40h40" stroke="${D}"/><g style="animation:fy 2s ease-in-out infinite"><rect x="18" y="22" width="12" height="14" rx="2"/><path d="M21 22v-3a3 3 0 0 1 6 0v3"/></g>`,
order_drop:`<g style="animation:fl2 3s ease-in-out infinite"><path d="M14 18a10 10 0 0 1 20 0l-6 8h-8z"/><path d="M20 26l2 6M28 26l-2 6"/><rect x="20" y="32" width="8" height="6" rx="1"/></g>`,
bathe:`<path d="M8 30h32"/><g stroke="${D}" style="animation:wv 1.6s linear infinite"><path d="M4 36q4-2 8 0t8 0t8 0t8 0t8 0t8 0"/></g><g stroke="${D}"><path d="M18 24q2-3 0-6" style="animation:up 2s infinite"/><path d="M28 24q2-3 0-6" style="animation:up 2s .8s infinite"/></g>`,
harvest_plant:`<path d="M24 40V20"/><path d="M24 26q-8-2-8-10q8 0 8 10M24 22q8-2 8-10q-8 0-8 10" style="transform-origin:24px 30px;animation:grow 2s infinite"/><path d="M8 40h32" stroke="${D}"/>`,
gather_low_tide:`<path d="M4 34q6-3 12 0" stroke="${D}" style="animation:wv 2s linear infinite"/><path d="M14 40q10-14 20 0z"/><path d="M19 40l5-10l5 10" stroke="${D}"/><path d="M4 42h40" stroke="${D}"/>`,
butcher:`<path d="M6 40h36" stroke="${D}"/><path d="M12 40q2-7 12-7t12 7" stroke="${D}"/><g style="transform-origin:36px 30px;animation:chop 1.4s ease-in-out infinite"><path d="M12 12h16v12H14a2 2 0 0 1-2-2z"/><path d="M28 16h12" stroke-width="4"/><circle cx="16" cy="16" r="1.2" fill="currentColor"/></g>`,
check_body:`<path d="M24 8a4 4 0 1 0 0.1 0M18 18h12l-2 12h-8zM20 30l-2 10M28 30l2 10"/><g style="animation:sw 2.4s ease-in-out infinite"><circle cx="34" cy="24" r="5"/><path d="M38 28l4 4"/></g>`,
pack_up_camp:`<path d="M6 38h36"/><g style="transform-origin:24px 38px;animation:rise 2s ease-in infinite reverse"><path d="M12 38L24 18L36 38"/></g><rect x="30" y="28" width="10" height="10" rx="2" stroke="${D}"/>`,
build_cairn:`<ellipse cx="24" cy="38" rx="12" ry="3"/><ellipse cx="24" cy="31" rx="9" ry="3"/><g style="animation:dn 2s ease-out infinite"><ellipse cx="24" cy="20" rx="6" ry="3"/></g>`,
leave_cache:`<path d="M8 40q16-16 32 0z" stroke="${D}"/><g style="animation:bob 2s infinite"><rect x="18" y="26" width="12" height="9" rx="2"/></g>`,
take_specimen:`<rect x="18" y="10" width="12" height="28" rx="6"/><path d="M18 18h12" stroke="${D}"/><g style="animation:dn 1.8s infinite" stroke="${D}"><path d="M24 2v6"/></g>`,
salvage:`<rect x="8" y="26" width="18" height="12" rx="2" stroke="${D}"/><g style="transform-origin:32px 22px;animation:rot 1.4s infinite"><path d="M26 30l12-12"/><circle cx="38" cy="16" r="4"/></g>`,
collect_rope:`<path d="M24 24a2 2 0 0 1 4 0a5 5 0 0 1-10 0a8 8 0 0 1 16 0a11 11 0 0 1-22 0a14 14 0 0 1 28 0" stroke-dasharray="90 60" style="animation:spiral 3s linear infinite"/>`,
inflate_boat:`<g style="transform-origin:28px 34px;animation:grow 1.6s infinite"><path d="M14 34h28a8 8 0 0 1-8 6H22a8 8 0 0 1-8-6z"/></g><rect x="6" y="18" width="6" height="16" rx="2"/><path d="M9 18V12" style="animation:bob .8s infinite"/>`,
first_aid:`<rect x="10" y="12" width="28" height="24" rx="4"/><path d="M24 18v12M18 24h12" style="transform-origin:24px 24px;animation:br 1.6s infinite"/>`,
dry_gear:`<path d="M6 12h36" stroke="${D}"/><g style="transform-origin:16px 12px;animation:rot 2.4s infinite"><path d="M12 12v4l-2 12h12l-2-12v-4"/></g><g stroke="${D}"><path d="M30 34q2-3 0-6" style="animation:up 2s infinite"/></g><path d="M26 40l8-4l8 4" stroke="${D}"/>`,
dry_smoke_food:`<path d="M10 40V14M38 40V14M10 16h28"/><g stroke="${D}" style="animation:bob 2s infinite"><path d="M16 16v10M24 16v12M32 16v9"/></g><path d="M20 38q2-3 0-6" stroke="${D}" style="animation:up 2s infinite"/>`,
cut_ice_hole:`<rect x="6" y="6" width="36" height="36" rx="6" stroke="${D}"/><path d="M12 14l6 4M30 32l6-3M34 12l-4 6" stroke="${D}"/><circle cx="24" cy="24" r="1" style="animation:ring 2.4s ease-out infinite"/><circle cx="24" cy="24" r="3" stroke="${D}" style="transform-origin:24px 24px;animation:spin 1.2s linear infinite" stroke-dasharray="4 3"/>`,
study_camp:`<path d="M8 36q8-4 16 0q8-4 16 0V14q-8-4-16 0q-8-4-16 0z"/><path d="M24 14v22" stroke="${D}"/><circle cx="38" cy="8" r="3" stroke="${D}" style="animation:br 2s infinite"/>`,
set_fish_trap:`<path d="M4 34q5-3 10 0t10 0t10 0t10 0" stroke="${D}" style="animation:wv 1.8s linear infinite"/><path d="M14 22h20l-4 12H18z"/><path d="M20 22v12M28 22v12" stroke="${D}"/>`,
read_geyser:`<path d="M8 40h32" stroke="${D}"/><path d="M20 40q4-4 8 0"/><g style="transform-origin:24px 38px;animation:gey 3s ease-out infinite"><path d="M24 38V12M20 18q4-6 8 0" stroke="${D}"/></g>`
};
