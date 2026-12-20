// Original vector backdrop. Seeded so both languages ship the same artwork.
export default function bay() {
  let seed = 791;
  const rand = n => (seed = seed * 16807 % 2147483647) % n;
  const repeat = (n, draw) => Array.from({length:n}, (_,i) => draw(i)).join("");
  const bar = (x,y,w,h) => `M${x} ${y}h${w}v${h}h-${w}Z`;
  const path = (color,d,alpha=1) => `<path fill="${color}" opacity="${alpha}" d="${d}"/>`;
  function towers(start, end, high, shade) {
    let city = "";
    for (let x = start; x < end;) {
      const w = 15 + rand(40);
      const h = 18 + rand(high);
      const y = 457 - h;
      city += path(shade,bar(x,y,w,h)+bar(x+4,y-6,w-10,7)+bar(x+8,y-rand(32)-4,1,36));
      city += path("#ff8f9c",bar(x<1120?x+w-6:x,y,6,h),.29);
      let lights = "";
      const strip = rand(3) === 0;
      for (let j=y+4;j<454;j+=6) {
        if(strip) lights += bar(x+2,j,w-4,1);
        else for(let k=x+3;k<x+w-4;k+=6) if(rand(6)<2) lights += bar(k,j,3,2);
      }
      city += path(rand(2)?"#ffd693":"#ed9cfa",lights,.63);
      x += w + rand(6);
    }
    return city;
  }
  const frond = path("#100b21","M0 0Q89 -120 173 -2Q90 -108 0 4Z"+
    repeat(40,i=>{
      const x=i*4, y=Math.round(-218*(x/173)*(1-x/173));
      const length=Math.round(8+32*Math.sin(i*.074))+rand(12);
      return `M${x} ${y}q15 1 ${11+rand(18)} ${length}q-14 -22 -29 -${length-4}Z`;
    }));
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1600 760" width="1600" height="760">
  <defs>
    <linearGradient id="sky" x2="0" y2="1">
      <stop stop-color="#20174c"/><stop offset=".34" stop-color="#824ca3"/>
      <stop offset=".63" stop-color="#ea7094"/><stop offset="1" stop-color="#ffc27d"/>
    </linearGradient>
    <radialGradient id="flare"><stop stop-color="#fff2a5"/><stop offset=".43" stop-color="#ff924f" stop-opacity=".7"/><stop offset="1" stop-color="#ff6c74" stop-opacity="0"/></radialGradient>
    <linearGradient id="bay" x2="0" y2="1"><stop stop-color="#ff958d"/><stop offset=".25" stop-color="#9955a2"/><stop offset=".7" stop-color="#392662"/><stop offset="1" stop-color="#130e26"/></linearGradient>
    <linearGradient id="night"><stop stop-color="#0c0916"/><stop offset=".27" stop-color="#0c0916" stop-opacity=".92"/><stop offset=".61" stop-color="#170f2c" stop-opacity="0"/></linearGradient>
    <g id="leaf">${frond}</g>
    <g id="palm" fill="#100b21">
      <circle r="16"/><path d="M-4 -3Q81 195 6 555H43Q84 204 6 -6Z"/>
      ${repeat(13,i=>`<use href="#leaf" transform="scale(${i%2?1:-1} 1) rotate(${-64+i*12}) scale(${.7+rand(50)/100})"/>`)}
    </g>
  </defs>
  <path fill="url(#sky)" d="M0 0H1600V460H0Z"/>
  <circle cx="1120" cy="350" r="410" fill="url(#flare)"/>
  ${path("#fff",repeat(135,()=>bar(rand(1600),rand(180),1,1)),.66)}
  <circle cx="1120" cy="327" r="109" fill="#fff3bc"/>
  ${path("#ffae88",repeat(6,i=>bar(1008,346+i*16,225,i+1)),.84)}
  ${path("#fcb0bc",repeat(35,()=>{
    const x=480+rand(1230), y=110+rand(245);
    return `M${x} ${y}l-120 6 92 -1 67 -4 -28 -3Z`;
  }),.28)}
  ${towers(470,1580,76,"#99507d")}
  ${towers(505,1000,218,"#402861")}
  ${towers(1200,1570,172,"#673474")}
  ${towers(510,1050,103,"#261943")}
  ${towers(1175,1590,68,"#31204c")}
  <path fill="url(#bay)" d="M0 457H1600V760H0Z"/>
  ${path("#472554",repeat(60,i=>bar(550+i*17,457,rand(16)+5,rand(92))),.38)}
  ${path("#ffe193",repeat(190,()=>{
    const y=rand(215);
    return bar(1120+rand(104+y)-70-(y>>1),458+y,rand(49)+1,rand(3)+1);
  }),.7)}
  ${path("#322155",repeat(720,()=>bar(420+rand(1200),457+rand(260),5+rand(84),1+rand(3))),.53)}
  ${path("#ffacbb",repeat(360,()=>bar(520+rand(1100),457+rand(200),rand(38)+1,1)),.66)}
  <path d="M460 476Q780 419 1050 451T1600 436" stroke="#211433" stroke-width="10" fill="none"/>
  ${repeat(21,i=>{
    const x=540+i*52;
    const y=Math.round(444+14*Math.sin((x-980)/162));
    return path("#211433",bar(x,y,8,490-y)+bar(x,y-15,1,16))+path("#ffcd86",bar(x,y-15,5,2));
  })}
  <g fill="#17102c">
    <path d="M720 680L1184 625L1404 622L1600 565V760H0V738Z"/>
    <path d="M978 186q15 -4 25 7q3 -12 20 -13q-16 5 -19 18Z M1035 158q9 -4 16 4q6 -9 17 -8q-11 2 -16 12Z M992 147l10 2 8 -5 -8 8Z"/>
  </g>
  <use href="#palm" transform="translate(1430 111) rotate(-9) scale(1.32)"/>
  <use href="#palm" transform="translate(1350 345) rotate(-7) scale(.63)"/>
  <use href="#palm" transform="translate(1605 251) rotate(14) scale(.82)"/>
  <use href="#palm" transform="translate(610 225) rotate(15) scale(.98)"/>
  <path d="M0 0H1600V760H0Z" fill="url(#night)"/>
  </svg>`;
}
