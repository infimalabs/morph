// Run from a browser-tool JavaScript cell with an owned Chromium tab.
// The only state mutations are user clicks on the localhost fixture.
const plane = ".lane-mosaic-plane";
const settled = `${plane}[data-measurement-pending="0"][data-measurement-phase="ready"]`;

const same = (actual, expected, reason) => {
  if (JSON.stringify(actual) !== JSON.stringify(expected)) {
    throw new Error(`${reason}: ${JSON.stringify(actual)} != ${JSON.stringify(expected)}`);
  }
};

async function measure(tab) {
  return tab.run(async ({ page }) => {
    const layoutCalls = (await page.metrics()).LayoutCount;
    const layout = await page.evaluate(() => {
      const view = document.querySelector(".lane-mosaic-plane");
      const bounds = view.getBoundingClientRect();
      const cards = [...view.querySelectorAll('[data-layout-phase="committed"]')].map(card => {
        const r = card.getBoundingClientRect();
        const data = card.dataset;
        const content = card.querySelector(".mosaic-message-content");
        if (!content || content.scrollHeight > content.clientHeight + 1 || r.left < bounds.left || r.right > bounds.right) {
          throw new Error(`card ${data.mosaicCardKey} clipped its content or crossed the track host`);
        }
        const marker = content.textContent.match(/Closing marker ([1-6])/);
        if (!marker || !Number.isInteger(+data.track) || !Number.isInteger(+data.span) || +data.track < 0 || +data.span < 1 || +data.track + +data.span > +view.dataset.trackCount) {
          throw new Error(`card ${data.mosaicCardKey} lost content or explicit placement`);
        }
        return {
          id: +marker[1],
          placement: [data.track, data.span, data.base, data.rows].map(Number),
          box: [r.x - bounds.x, r.y - bounds.y + view.scrollTop, r.width, r.height].map(x => Math.round(x * 64) / 64),
          pending: +data.messagePendingCount,
          ack: +data.messageAckCount,
        };
      });
      return {
        cards, width: +view.dataset.committedWidth, commits: +view.dataset.planeCommits,
        reads: document.querySelector("#probe-reads").textContent.trim().split("\n").filter(Boolean),
        scroll: {
          owner: getComputedStyle(view).overflowY, top: view.scrollTop,
          extent: view.scrollHeight - view.clientHeight,
          body: document.scrollingElement.scrollHeight - document.scrollingElement.clientHeight,
        },
      };
    });
    return { ...layout, layoutCalls };
  });
}

function geometry(sample) {
  return sample.cards.map(({ id, placement, box }) => ({ id, placement, box }));
}

async function width(tab, mode) {
  await tab.click("#probe-width");
  await tab.run(async ({ page }, mode) => {
    await page.waitForFunction(expected => {
      const view = document.querySelector(".lane-mosaic-plane");
      const w = +view?.dataset.committedWidth;
      return view?.dataset.measurementPending === "0" && (expected === "narrow" ? w > 0 && w < 500 : w > 1600);
    }, {}, mode);
  }, { args: [mode] });
  return measure(tab);
}

async function quiet(tab, before, trigger, expected) {
  if (Array.isArray(trigger)) await tab.clickAt(...trigger);
  else await tab.click(trigger);
  if (expected) await tab.waitForSelector(expected);
  const after = await measure(tab);
  same(after.commits, before.commits, `${trigger} commits`);
  same(after.reads, before.reads, `${trigger} measurement calls`);
  same(after.scroll.top, before.scroll.top, `${trigger} scrolled the reader`);
  same(geometry(after), geometry(before), `${trigger} movement`);
  return after;
}

function readingShape(sample) {
  const ratio = sample.cards.map(({ id, box: [, , w, h] }) => [id, +(h / w).toFixed(3)]);
  return ratio.sort((a, b) => a[0] - b[0]).map(([, value]) => value);
}

export default async function (tab, url, { capture } = {}) {
  const bills = {};
  const wide = {};
  for (const policy of ["original", "never", "always", "direct", "morph"]) {
    await tab.goto(`${url}?${policy}`);
    await tab.waitForSelector(settled);
    const initial = await measure(tab);
    same(initial.cards.map(({ id }) => id), [6, 5, 4, 3, 2, 1], "newest-first DOM order");
    if (initial.width < 1600 || initial.scroll.owner !== "auto" || initial.scroll.body !== 0) {
      throw new Error(`unexpected scroll ownership or width: ${JSON.stringify(initial.scroll)}, ${initial.width}`);
    }
    const rerender = await quiet(tab, initial, "#probe-rerender", '#probe-controls[data-revision="1"]');
    const label = await quiet(tab, rerender, "#probe-label", 'article[aria-label*="Dawn"]');
    const receipt = await quiet(tab, label, "#probe-present", 'article[data-message-ack-count="1"]');
    same(receipt.cards.map(({ pending, ack }) => [pending, ack]), Array.from({length: 6}, () => [0, 1]), "receipt changed presentation");
    const drawer = `${plane} .message-actions-drawer`;
    // Use actual pointer coordinates; selector clicks can scroll an opener into view.
    const clickPoint = (selector) => tab.evaluate(selector => {
      const view = document.querySelector(".lane-mosaic-plane");
      const bounds = view.getBoundingClientRect();
      for (const node of view.querySelectorAll(selector)) {
        const box = node.getBoundingClientRect();
        const x = box.left + box.width / 2;
        const y = box.top + box.height / 2;
        if (y >= bounds.top && y < bounds.bottom && node.contains(document.elementFromPoint(x, y))) {
          return [x, y];
        }
      }
      throw new Error("no visible action drawer");
    }, selector);
    await quiet(tab, receipt, await clickPoint(".message-actions-opener"), `${drawer}[open]`);
    await quiet(tab, receipt, await clickPoint(".message-actions-drawer[open] .message-actions-opener"));
    same(await tab.count(`${drawer}[open]`), 0, "closed the opened overlay");
    const narrow = await width(tab, "narrow");
    if (narrow.scroll.owner !== "auto" || narrow.scroll.extent <= 0 || narrow.scroll.body !== 0) {
      throw new Error(`narrow view does not own its overflow: ${JSON.stringify(narrow.scroll)}`);
    }
    await tab.hover(plane);
    await tab.scroll(0, 220);
    await tab.run(async ({ page }) => {
      await page.waitForFunction(() => document.querySelector(".lane-mosaic-plane").scrollTop > 0);
    });
    const reading = await measure(tab);
    same(geometry(reading), geometry(narrow), "scroll did not rearrange cards");
    await quiet(tab, reading, "#probe-rerender", '#probe-controls[data-revision="2"]');
    if (capture && policy === "morph") {
      await tab.run(async ({ page }, path) => { await page.screenshot({ path }); }, { args: [`${capture}/narrow.png`] });
    }
    const restored = await width(tab, "wide");
    same(geometry(restored), geometry(initial), `${policy} return geometry`);
    wide[policy] = geometry(restored);
    bills[policy] = {
      reads: [initial.reads.length, narrow.reads.length - initial.reads.length, restored.reads.length - narrow.reads.length],
      layoutCount: [initial.layoutCalls, narrow.layoutCalls - initial.layoutCalls, restored.layoutCalls - narrow.layoutCalls],
      quietLayouts: receipt.layoutCalls - initial.layoutCalls,
      wideRatio: readingShape(initial), narrowRatio: readingShape(narrow),
      wideSlots: initial.cards.map(({ placement }) => placement),
      observed: initial.reads.map(line => line.split(" ").slice(1).map(Number)),
    };
    if (capture && policy === "morph") {
      await tab.run(async ({ page }, path) => { await page.screenshot({ path }); }, { args: [`${capture}/wide.png`] });
    }
  }
  same(wide.direct, wide.always, "direct reproduces the complete observation oracle");
  same(wide.morph, wide.always, "Morph reproduces the complete observation oracle");
  same(bills.morph.reads, bills.direct.reads, "same purchases at every transition");
  return bills;
}
