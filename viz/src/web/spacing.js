// Run the viewer's compiled module in a private instance, without WebGL.
// The page keeps its vertices; only the packed positions change hands.
// Imported by wasm-bindgen in web.rs.
export {cancel_spacing, dispatch};

let active;

function cancel_spacing() {
  active?.terminate();
  active = undefined;
}

function dispatch(bindings, module, chart, aligned, points, stride, receive) {
  const xyz = new Float32Array(3 * points.length / stride);
  for (let i = 0, j = 0; i < points.length; i += stride) {
    xyz[j++] = points[i];
    xyz[j++] = points[i + 1];
    xyz[j++] = points[i + 2];
  }
  const worker = active = new Worker(import.meta.url, {type: 'module'});
  // An answer may already be queued when a different placement retires
  // this worker. Even returning to the same placement starts a new request.
  function publish({pair, hole, failed = false}) {
    if (active !== worker) return;
    if (failed || pair === undefined || hole !== undefined) cancel_spacing();
    receive(pair, hole, failed);
  }
  worker.onmessage = ({data}) => publish(data);
  worker.onerror = worker.onmessageerror = event => {
    event.preventDefault();
    publish({failed: true});
  };
  worker.postMessage({bindings, module, chart, aligned, xyz}, [xyz.buffer]);
}

if (typeof document === 'undefined') {
  self.onmessage = async ({data: {bindings, module, chart, aligned, xyz}}) => {
    try {
      const {initSync, read_spacing} = await import(bindings);
      const wasm = initSync({module});
      let pair;
      const hole = read_spacing(chart, aligned, xyz, distance => {
        pair = distance;
        self.postMessage({pair});
      });
      // A refused cell reading supersedes even an earlier pair.
      self.postMessage({pair: hole === undefined ? undefined : pair, hole,
                        heap: wasm.memory.buffer.byteLength});
    } catch (error) {
      self.postMessage({failed: true, reason: String(error)});
    }
  };
  self.onmessageerror = () => self.postMessage({failed: true});
}
