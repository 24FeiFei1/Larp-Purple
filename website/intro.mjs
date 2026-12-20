import {
  AmbientLight, Color, DirectionalLight, ExtrudeGeometry, Fog, Group, Mesh,
  MeshBasicMaterial, MeshStandardMaterial, Path, PerspectiveCamera, PlaneGeometry,
  Scene, Shape, WebGLRenderer
} from "three";

// Draw the two strokes of the LP mark in the same 64-unit grid as mark.svg.
function monogram(scene) {
  const l = new Shape();
  l.moveTo(0, 64);
  for (const [x, y] of [[12, 64], [12, 12], [40, 12], [40, 0], [0, 0]]) l.lineTo(x, y);
  l.closePath();
  const p = new Shape();
  p.moveTo(22, 64);
  p.lineTo(46, 64);
  p.absarc(46, 46, 18, Math.PI / 2, -Math.PI / 2, true);
  p.lineTo(34, 28);
  p.lineTo(34, 21);
  p.lineTo(22, 21);
  p.closePath();
  const counter = new Path();
  counter.moveTo(34, 40);
  counter.lineTo(46, 40);
  counter.absarc(46, 46, 6, -Math.PI / 2, Math.PI / 2, false);
  counter.lineTo(34, 52);
  counter.closePath();
  p.holes.push(counter);
  const group = new Group();
  scene.add(group);
  for (const shape of [l, p]) {
    const geo = new ExtrudeGeometry(shape, {
      depth: 7, bevelSize: .65, bevelThickness: .7, bevelSegments: 4, curveSegments: 32
    });
    geo.translate(-32, -32, -3.5);
    group.add(new Mesh(geo, new MeshStandardMaterial({
      color: shape === l ? 0xfffaff : 0xae86ff, roughness: .32, metalness: .22
    })));
  }
  return group;
}

export function start(stage, seek, finish) {
  const renderer = new WebGLRenderer({antialias: true, alpha: true});
  const canvas = renderer.domElement;
  stage.prepend(canvas);
  const scene = new Scene();
  scene.fog = new Fog(new Color(0x29163d), 260, 600);
  const camera = new PerspectiveCamera(36, 16 / 9, .1, 1000);
  const mark = monogram(scene);
  scene.add(new AmbientLight(0xb897f8, 1.25));
  const key = new DirectionalLight(0xfff8ec, 2.7);
  const rim = new DirectionalLight(0xff7890, 4);
  rim.position.set(3, 1, -2);
  scene.add(key, rim);

  // Perspective runway markings move from the horizon to the edge of the frame.
  const stripe = new PlaneGeometry(1.4, 40).rotateX(-Math.PI / 2);
  const paint = new MeshBasicMaterial({color: 0xffb194});
  const lights = Array.from({length: 20}, () => new Mesh(stripe, paint));
  scene.add(...lights);
  const reduced = matchMedia("(prefers-reduced-motion: reduce)").matches;
  let frame, pointer = 0, position = reduced ? 1 : 0, running = !reduced;
  const clamp = n => Math.max(0, Math.min(1, n));
  const ease = n => .5 - .5 * Math.cos(Math.PI * clamp(n));
  function draw() {
    const t = position;
    const join = ease((t - .09) / .46);
    const settle = ease((t - .52) / .42);
    camera.position.set(0, -21 + 21 * join, 275 - 152 * join + 54 * settle);
    camera.lookAt(0, 0, 0);
    key.position.set(-4 + 7 * t, 2, 4);
    for (const [i, mesh] of lights.entries()) {
      mesh.position.set(i % 2 ? 62 : -62, -50, -490 + 74 * Math.floor(i / 2) + 219 * t);
    }
    mark.children[0].position.set(-140 * (1 - join), -35 * (1 - join), 0);
    mark.children[1].position.set(140 * (1 - join), 35 * (1 - join), 0);
    mark.rotation.set(.34 * (1 - settle), -1.65 + 2 * join - .35 * settle + pointer, 0);
    stage.classList.toggle("lockup", t >= .78);
    seek.value = Math.round(t * 1000);
    renderer.render(scene, camera);
  }
  const resize = new ResizeObserver(() => {
    renderer.setPixelRatio(Math.min(devicePixelRatio, 1.5));
    renderer.setSize(stage.clientWidth, stage.clientHeight, false);
    draw();
  });
  resize.observe(stage);
  let last = performance.now();
  function tick(now) {
    position = clamp(position + Math.min(now - last, 100) / 9000);
    last = now;
    draw();
    if (position < 1) frame = requestAnimationFrame(tick);
    else {
      running = false;
      finish();
    }
  }
  function pause() {
    running = false;
    cancelAnimationFrame(frame);
  }
  seek.oninput = () => {
    pause();
    position = seek.valueAsNumber / 1000;
    draw();
    finish();
  };
  canvas.onpointermove = event => {
    if (reduced) return;
    pointer = .65 * (event.offsetX / canvas.clientWidth - .5);
    if (!running) draw();
  };
  canvas.onpointerleave = () => {
    pointer = 0;
    if (!running) draw();
  };
  draw();
  if (running) frame = requestAnimationFrame(tick);
  return {
    running,
    toggle() {
      if (running) pause();
      else {
        if (position >= 1) position = 0;
        running = true;
        last = performance.now();
        frame = requestAnimationFrame(tick);
      }
      return running;
    },
    dispose() {
      pause();
      seek.oninput = null;
      resize.disconnect();
      for (const mesh of [...mark.children, lights[0]]) {
        mesh.geometry.dispose();
        mesh.material.dispose();
      }
      renderer.dispose();
      renderer.forceContextLoss();
      canvas.remove();
      stage.classList.remove("lockup");
    }
  };
}
