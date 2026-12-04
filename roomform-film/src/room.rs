use fframes::{Svgr, svgr};

// A side elevation keeps the speaker, listener and measurement point in one plane.
pub fn interior<'a>(time: f32, kitchen: bool, frame_angle: f32) -> Svgr<'a> {
    let sink = ((time - 0.3) / 1.2).clamp(0., 1.);
    let settle = sink * sink * (3. - 2. * sink);
    let wave = |offset: f32| ((time * 0.45 + offset) % 1.).max(0.);
    let furnishing = if kitchen {
        svgr!(<g>
          <rect x="45" y="346" width="855" height="32" fill="#d2a580"/>
          <path d="M66 378H878V535H66Z" fill="#85998a"/>
          <path d="M336 382V531 M608 382V531 M81 431H316 M352 431H589 M625 431H861" fill="none" stroke="#455650" stroke-width="4"/>
          <path d="M160 345V301Q160 270 186 270Q211 270 211 302" fill="none" stroke="#d7cdab" stroke-width="9"/>
          <path d="M607 110V178 M800 110V178 M587 195L607 170L627 195Z M780 195L800 170L820 195Z" fill="#ddae81" stroke="#ddae81" stroke-width="4"/>
          <path d="M475 345L460 295H501L509 345Z" fill="#617571"/>
          <path d="M482 317Q437 273 452 253Q482 263 482 317 M481 307Q478 243 507 248Q509 274 481 307" fill="#a5bba4"/>
          <rect x="690" y="256" width="72" height="89" rx="6" fill="#343f3d"/>
          <circle cx="726" cy="311" r="21" fill="#182221" stroke="#98aaa0" stroke-width="3"/>
          <circle cx="726" cy="277" r="7" fill="#d0a47b"/>
        </g>)
    } else {
        svgr!(<g>
          <rect x="50" y="196" width="245" height="132" rx="6" fill="#111e20" stroke="#63736f" stroke-width="5"/>
          <path d="M78 299L153 225H170L95 299Z" fill="#233233"/>
          <rect x="72" y="340" width="205" height="16" rx="7" fill="#111a1a" stroke="#c49f7d" stroke-width="2"/>
          <path d="M39 365H311V383H39Z M61 380H71V481H61Z M280 380H290V481H280Z" fill="#b68e70"/>
          <rect x="338" y="292" width="67" height="94" rx="4" fill="#c59d79"/>
          <rect x="344" y="296" width="55" height="85" rx="2" fill="#253130"/>
          <circle cx="371" cy="352" r="19" fill="#0d1819" stroke="#8da095" stroke-width="3"/>
          <circle cx="371" cy="312" r="6" fill="#d5aa86"/>
          <path d="M367 387H375V476H367Z M347 477H396V482H347Z" fill="#77857b"/>
          <path d="M540 409Q544 389 563 389H800Q813 326 841 326H875Q899 326 899 352V474H540Z" fill="#789789"/>
          <path d="M545 450H898V482H545Z" fill="#4a6b60"/>
          <path d="M558 482V499 M877 482V499" stroke="#cead88" stroke-width="10"/>
          <g transform={format!("translate({:.1} {:.1})", (1.-settle)*42.,(settle-1.)*47.)}>
            <path d="M768 377Q756 407 742 413L658 414L634 474" fill="none" stroke="#273935" stroke-width="33" stroke-linecap="round"/>
            <path d="M783 380Q780 425 749 427H696L672 484" fill="none" stroke="#3b4b42" stroke-width="31" stroke-linecap="round"/>
            <path d="M669 491H644 M631 484H609" stroke="#dfcfac" stroke-width="12" stroke-linecap="round"/>
            <path d="M758 279Q780 274 792 299L791 375Q773 404 736 386L741 325Z" fill="#dc9167"/>
            <path d="M752 276L755 291L773 283L770 263Z" fill="#bb805e"/>
            <path d="M735 236Q738 215 758 216Q784 216 783 242L774 268Q762 281 744 269L739 257L731 254Z" fill="#dbac83"/>
            <path d="M733 238Q728 210 753 207Q780 200 790 225Q792 244 776 250L770 238Q757 237 748 230Z" fill="#342e28"/>
            <path d="M767 312L742 353L686 354" fill="none" stroke="#d9a77f" stroke-width="14" stroke-linecap="round"/>
            <path d="M766 306L751 332" stroke="#d18156" stroke-width="23" stroke-linecap="round"/>
            <path d="M695 364L669 319H659L683 371H735V364Z" fill="#b9c9b8"/>
          </g>
          <path d="M711 480V266 M694 481H727" fill="none" stroke="#bbc6b8" stroke-width="4"/>
          <rect x="705" y="236" width="12" height="35" rx="6" fill="#ffb57e"/>
        </g>)
    };
    let waves = (0..3).map(|i| {
        let q = wave(i as f32 / 3.);
        let x = if kitchen { 715.-q*150. } else { 397.+q*145. };
        let y = if kitchen { 289. } else { 325. };
        let width = if kitchen { -13. } else { 13. };
        svgr!(<path d={format!("M{x} {}q{width} 22 0 44",y-22.)} fill="none" stroke="#f0b37e" stroke-width="3" opacity={0.75*(1.-q)}/>)
    }).collect::<Vec<_>>();
    svgr!(<g>
      <rect x="0" y="0" width="948" height="590" rx="20" fill="#243333"/>
      <path d="M0 480L948 462V590H0Z" fill="#2c403d"/>
      <path d="M31 481L919 465" stroke="#6b7970" stroke-width="2"/>
      <g transform={format!("rotate({frame_angle:.2} 611 63)")}><path d="M480 65H742V183H480Z" fill="#3b5653"/>
      <path d="M487 175L558 105L605 145L684 82L737 148V179Z" fill="#68847a"/>
      <circle cx="543" cy="98" r="15" fill="#ceab80"/></g>
      {furnishing}{waves}
    </g>)
}
