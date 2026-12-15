// Objective exclusion test: posts a magenta arrow, captures the screen with GDI
// BitBlt and reports whether any of its pixels made it into the capture.
// Run twice: with the overlay excluded (expected 0 hits) and with
// --capture-visible (expected > 0 hits, proving the test can see it at all).
const http = require('http');
const { execFileSync } = require('child_process');
const fs = require('fs');
const path = require('path');

const port = 47821;
const token = 'unchess-local';

const payload = {
  visible: false,
  dpr: 1,
  panelX: 0, panelY: 0, panelWidth: 254,
  headEval: '', subtitle: '', note: '',
  rows: [],
  // A thick horizontal band across the upper-middle of the screen.
  arrows: [{ x1: 200, y1: 260, x2: 1200, y2: 260, color: 0xFF00FF, width: 40, opacity: 1 }]
};

const body = JSON.stringify(payload);

function post() {
  return new Promise((resolve, reject) => {
    const req = http.request({
      host: '127.0.0.1', port, path: '/' + token + '/state', method: 'POST',
      headers: { 'content-type': 'application/json', 'content-length': Buffer.byteLength(body) }
    }, (res) => {
      res.resume();
      res.on('end', () => resolve(res.statusCode));
    });
    req.on('error', reject);
    req.write(body);
    req.end();
  });
}

function capture(file) {
  const ps = `
Add-Type -AssemblyName System.Drawing
Add-Type -AssemblyName System.Windows.Forms
$b = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
$bmp = New-Object System.Drawing.Bitmap($b.Width, $b.Height)
$g = [System.Drawing.Graphics]::FromImage($bmp)
$g.CopyFromScreen($b.X, $b.Y, 0, 0, (New-Object System.Drawing.Size($b.Width, $b.Height)))
$g.Dispose()
$bmp.Save('${file.replace(/\\/g, '\\\\')}', [System.Drawing.Imaging.ImageFormat]::Png)
$bmp.Dispose()
Write-Output "$($b.Width)x$($b.Height)"
`;
  return execFileSync('powershell', ['-NoProfile', '-ExecutionPolicy', 'Bypass', '-Command', ps],
    { encoding: 'utf8' }).trim();
}

function countMagenta(file) {
  const ps = `
Add-Type -AssemblyName System.Drawing
$bmp = [System.Drawing.Bitmap]::FromFile('${file.replace(/\\/g, '\\\\')}')
$hits = 0
for ($y = 0; $y -lt $bmp.Height; $y += 2) {
  for ($x = 0; $x -lt $bmp.Width; $x += 2) {
    $c = $bmp.GetPixel($x, $y)
    if ($c.R -gt 200 -and $c.G -lt 70 -and $c.B -gt 200) { $hits++ }
  }
}
$bmp.Dispose()
Write-Output $hits
`;
  return Number(execFileSync('powershell', ['-NoProfile', '-ExecutionPolicy', 'Bypass', '-Command', ps],
    { encoding: 'utf8' }).trim());
}

(async () => {
  const status = await post();
  console.log('POST ->', status);
  await new Promise((r) => setTimeout(r, 900));

  const file = path.join(__dirname, 'exclusion-test.png');
  console.log('screen', capture(file));
  const hits = countMagenta(file);
  console.log('magenta pixels in capture:', hits);

  // Always clear the test arrow again: it is excluded from capture, so it would
  // otherwise stay on the physical screen unnoticed.
  payload.arrows = [];
  await post();
  await new Promise((r) => setTimeout(r, 300));
  console.log('test arrow cleared');

  const mode = process.argv[2] || 'excluded';
  if (mode === 'excluded') {
    console.log(hits === 0 ? 'PASS overlay is invisible to capture' : 'FAIL overlay leaked into capture');
    process.exit(hits === 0 ? 0 : 1);
  } else {
    console.log(hits > 0 ? 'PASS renderer is visible to capture (test is valid)' : 'FAIL renderer drew nothing');
    process.exit(hits > 0 ? 0 : 1);
  }
})();
