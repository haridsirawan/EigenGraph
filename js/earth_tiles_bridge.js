// EigenGraph GeoStream & Persistent Earth Tile Cache Bridge (extracted from index.html in v1.0.7 U08)
(function () {
window.EigenGraphGeoStreamBridge = (function () {
  let pendingEvents = [];

  function enuToLatLon(originLat, originLon, eastM, northM) {
    const R = 6378137.0;
    const rad = Math.PI / 180.0;
    const cosLat = Math.max(0.15, Math.cos(originLat * rad));
    const lat = originLat + (northM / R) / rad;
    const lon = originLon + (eastM / (R * cosLat)) / rad;
    return [lat, lon];
  }

  async function fetchWithTimeout(url, options, timeoutMs) {
    const ctrl = typeof AbortController !== "undefined" ? new AbortController() : null;
    const timer = ctrl ? setTimeout(() => { try { ctrl.abort(); } catch (_) {} }, timeoutMs) : null;
    try {
      const resp = await fetch(url, ctrl ? { ...(options || {}), signal: ctrl.signal } : options);
      return resp;
    } finally {
      if (timer) clearTimeout(timer);
    }
  }

  async function fetchOpenMeteoElevation(lat, lon, radiusM, gridRes) {
    const n = Math.max(5, Math.min(13, Number(gridRes || 9)));
    const r = Math.max(60, Math.min(1200, Number(radiusM || 220)));
    const lats = [];
    const lons = [];
    const denom = n - 1;
    for (let iy = 0; iy < n; iy++) {
      const northM = -r + 2.0 * r * (iy / denom);
      for (let ix = 0; ix < n; ix++) {
        const eastM = -r + 2.0 * r * (ix / denom);
        const [la, lo] = enuToLatLon(lat, lon, eastM, northM);
        lats.push(la.toFixed(6));
        lons.push(lo.toFixed(6));
      }
    }
    const url = `https://api.open-meteo.com/v1/elevation?latitude=${lats.join(",")}&longitude=${lons.join(",")}`;
    const res = await fetchWithTimeout(url, { method: "GET" }, 12000);
    if (!res.ok) throw new Error(`Open-Meteo HTTP ${res.status}`);
    return await res.text();
  }

  async function fetchOverpassOsm(lat, lon, radiusM) {
    const r = Math.round(Math.max(80, Math.min(900, Number(radiusM || 220))));
    const ql = `[out:json][timeout:14];(way["building"](around:${r},${lat},${lon});way["highway"](around:${r},${lat},${lon});way["waterway"](around:${r},${lat},${lon});way["natural"="water"](around:${r},${lat},${lon}););out geom 260;`;
    const endpoints = [
      "https://overpass-api.de/api/interpreter",
      "https://overpass.kumi.systems/api/interpreter"
    ];
    let lastErr = null;
    for (const ep of endpoints) {
      try {
        const body = new URLSearchParams({ data: ql }).toString();
        const res = await fetchWithTimeout(
          ep,
          {
            method: "POST",
            headers: { "Content-Type": "application/x-www-form-urlencoded;charset=UTF-8" },
            body
          },
          15000
        );
        if (!res.ok) throw new Error(`Overpass HTTP ${res.status}`);
        return await res.text();
      } catch (err) {
        lastErr = err;
      }
    }
    throw lastErr || new Error("Overpass endpoints unavailable");
  }

  return {
    geocodeSearch: (reqId, query) => {
      const numId = Number(reqId || 0);
      const q = String(query || "").trim();
      (async () => {
        try {
          const url = `https://nominatim.openstreetmap.org/search?format=json&limit=6&q=${encodeURIComponent(q)}`;
          const res = await fetchWithTimeout(url, { headers: { "Accept": "application/json" } }, 10000);
          if (!res.ok) throw new Error(`Nominatim HTTP ${res.status}`);
          const json = await res.text();
          pendingEvents.push({
            kind: "geocode",
            request_id: numId,
            ok: true,
            query: q,
            json,
            error: null
          });
        } catch (err) {
          pendingEvents.push({
            kind: "geocode",
            request_id: numId,
            ok: false,
            query: q,
            json: "[]",
            error: (err && err.message) ? err.message : String(err)
          });
        }
      })();
      return true;
    },
    fetchRealWorldSite: (reqId, lat, lon, radiusM, gridRes, placeLabel) => {
      const numId = Number(reqId || 0);
      const la = Number(lat || 0);
      const lo = Number(lon || 0);
      const r = Number(radiusM || 220);
      const n = Number(gridRes || 9);
      const label = String(placeLabel || `${la.toFixed(4)}, ${lo.toFixed(4)}`);
      (async () => {
        const [demRes, osmRes] = await Promise.allSettled([
          fetchOpenMeteoElevation(la, lo, r, n),
          fetchOverpassOsm(la, lo, r)
        ]);
        const elevationJson = demRes.status === "fulfilled" ? demRes.value : null;
        const overpassJson = osmRes.status === "fulfilled" ? osmRes.value : null;
        const errs = [];
        if (demRes.status === "rejected") errs.push("DEM: " + String(demRes.reason));
        if (osmRes.status === "rejected") errs.push("OSM: " + String(osmRes.reason));
        pendingEvents.push({
          kind: "site_bundle",
          request_id: numId,
          ok: Boolean(elevationJson || overpassJson),
          lat: la,
          lon: lo,
          radius_m: r,
          grid_res: n,
          place_label: label,
          elevation_json: elevationJson,
          overpass_json: overpassJson,
          error: errs.length > 0 ? errs.join(" | ") : null
        });
      })();
      return true;
    },
    pollEventsJson: () => {
      if (pendingEvents.length === 0) return "";
      const drained = pendingEvents.splice(0, pendingEvents.length);
      return JSON.stringify(drained);
    }
  };
})();

window.EigenGraphTileBridge = (function () {
  const TILE_SIZE = 256;
  const MAX_READY_QUEUE = 32;
  const readyQueue = [];
  const inFlightKeys = new Set();
  let lastBytes = new Uint8Array(0);
  const DEM_GRID_RES = 33;
  const MAX_DEM_READY_QUEUE = 24;
  const demReadyQueue = [];
  const demInFlightKeys = new Set();
  let lastDemElevs = new Float32Array(0);
  const MAX_OSM_READY_QUEUE = 8;
  const osmReadyQueue = [];
  const osmInFlightKeys = new Set();
  let tileCanvas = null;
  let tileCtx = null;

  // Persistent browser IndexedDB LRU cache (zero external dependencies)
  const CACHE_DB_NAME = "eigengraph-earth-cache-v1";
  const CACHE_STORE_NAME = "entries";
  const CACHE_DB_VERSION = 1;
  const MAX_CACHE_ENTRIES = 1200;
  const MAX_CACHE_BYTES = 67108864;
  const IMG_DEM_TTL_MS = 30 * 24 * 60 * 60 * 1000;
  const OSM_TTL_MS = 7 * 24 * 60 * 60 * 1000;
  let cacheDbPromise = null;
  let writesSincePrune = 0;
  let cacheStats = {
    supported: typeof indexedDB !== "undefined",
    imagery_tiles: 0,
    dem_tiles: 0,
    osm_tiles: 0,
    total_bytes: 0,
    cache_hits: 0,
    network_fetches: 0
  };

  function openCacheDb() {
    if (!cacheStats.supported) return Promise.resolve(null);
    if (cacheDbPromise) return cacheDbPromise;
    cacheDbPromise = new Promise((resolve) => {
      try {
        const req = window.indexedDB.open(CACHE_DB_NAME, CACHE_DB_VERSION);
        req.onupgradeneeded = () => {
          const db = req.result;
          if (!db.objectStoreNames.contains(CACHE_STORE_NAME)) {
            const store = db.createObjectStore(CACHE_STORE_NAME, { keyPath: "key" });
            store.createIndex("by_ts", "ts", { unique: false });
          }
        };
        req.onsuccess = () => resolve(req.result);
        req.onerror = () => {
          cacheStats.supported = false;
          resolve(null);
        };
      } catch (_) {
        cacheStats.supported = false;
        resolve(null);
      }
    });
    return cacheDbPromise;
  }

  function adjustStatsForKind(kind, countDelta, byteDelta) {
    if (kind === "img") cacheStats.imagery_tiles = Math.max(0, cacheStats.imagery_tiles + countDelta);
    else if (kind === "dem") cacheStats.dem_tiles = Math.max(0, cacheStats.dem_tiles + countDelta);
    else if (kind === "osm") cacheStats.osm_tiles = Math.max(0, cacheStats.osm_tiles + countDelta);
    cacheStats.total_bytes = Math.max(0, cacheStats.total_bytes + byteDelta);
  }

  async function hydrateCacheStats() {
    const db = await openCacheDb();
    if (!db) return;
    try {
      const tx = db.transaction(CACHE_STORE_NAME, "readonly");
      const store = tx.objectStore(CACHE_STORE_NAME);
      const req = store.openCursor();
      let img = 0, dem = 0, osm = 0, bytes = 0;
      await new Promise((resolve) => {
        req.onsuccess = (ev) => {
          const cur = ev.target.result;
          if (!cur) { resolve(); return; }
          const val = cur.value;
          if (val) {
            if (val.kind === "img") img += 1;
            else if (val.kind === "dem") dem += 1;
            else if (val.kind === "osm") osm += 1;
            bytes += Number(val.size || 0);
          }
          cur.continue();
        };
        req.onerror = () => resolve();
      });
      cacheStats.imagery_tiles = img;
      cacheStats.dem_tiles = dem;
      cacheStats.osm_tiles = osm;
      cacheStats.total_bytes = bytes;
    } catch (_) {}
  }

  async function idbCacheGet(key) {
    const db = await openCacheDb();
    if (!db) return null;
    return await new Promise((resolve) => {
      try {
        const tx = db.transaction(CACHE_STORE_NAME, "readonly");
        const req = tx.objectStore(CACHE_STORE_NAME).get(key);
        req.onsuccess = () => resolve(req.result || null);
        req.onerror = () => resolve(null);
      } catch (_) {
        resolve(null);
      }
    });
  }

  async function idbCacheTouch(entry) {
    const db = await openCacheDb();
    if (!db || !entry) return;
    try {
      const tx = db.transaction(CACHE_STORE_NAME, "readwrite");
      entry.ts = Date.now();
      tx.objectStore(CACHE_STORE_NAME).put(entry);
    } catch (_) {}
  }

  async function idbCachePruneIfNeeded() {
    const totalCount = cacheStats.imagery_tiles + cacheStats.dem_tiles + cacheStats.osm_tiles;
    if (totalCount <= MAX_CACHE_ENTRIES && cacheStats.total_bytes <= MAX_CACHE_BYTES) return;
    const db = await openCacheDb();
    if (!db) return;
    try {
      const tx = db.transaction(CACHE_STORE_NAME, "readwrite");
      const store = tx.objectStore(CACHE_STORE_NAME);
      const idx = store.index("by_ts");
      const req = idx.openCursor();
      let curCount = totalCount;
      let curBytes = cacheStats.total_bytes;
      await new Promise((resolve) => {
        req.onsuccess = (ev) => {
          const cur = ev.target.result;
          if (!cur || (curCount <= MAX_CACHE_ENTRIES * 0.9 && curBytes <= MAX_CACHE_BYTES * 0.85)) {
            resolve();
            return;
          }
          const val = cur.value;
          const sz = Number((val && val.size) || 0);
          const kind = val && val.kind;
          cur.delete();
          curCount -= 1;
          curBytes = Math.max(0, curBytes - sz);
          if (kind) adjustStatsForKind(kind, -1, -sz);
          cur.continue();
        };
        req.onerror = () => resolve();
      });
    } catch (_) {}
  }

  async function idbCachePut(key, kind, data, sizeBytes) {
    const db = await openCacheDb();
    if (!db) return;
    const sz = Math.max(0, Number(sizeBytes || 0));
    try {
      const existing = await idbCacheGet(key);
      const tx = db.transaction(CACHE_STORE_NAME, "readwrite");
      tx.objectStore(CACHE_STORE_NAME).put({
        key,
        kind,
        data,
        size: sz,
        ts: Date.now()
      });
      if (existing) {
        adjustStatsForKind(kind, 0, sz - Number(existing.size || 0));
      } else {
        adjustStatsForKind(kind, 1, sz);
      }
      writesSincePrune += 1;
      if (writesSincePrune >= 20) {
        writesSincePrune = 0;
        void idbCachePruneIfNeeded();
      }
    } catch (_) {}
  }

  // Hydrate cache counters asynchronously on boot
  void hydrateCacheStats();

  function ensureCanvas() {
    if (!tileCanvas) {
      tileCanvas = document.createElement("canvas");
      tileCanvas.width = TILE_SIZE;
      tileCanvas.height = TILE_SIZE;
      tileCtx = tileCanvas.getContext("2d", { willReadFrequently: true });
    }
    return tileCtx;
  }

  function tileUrlList(basemapId, z, x, y) {
    switch (basemapId) {
      case "satellite":
      case "hybrid":
        return [
          `https://server.arcgisonline.com/ArcGIS/rest/services/World_Imagery/MapServer/tile/${z}/${y}/${x}`
        ];
      case "street":
        return [
          `https://a.basemaps.cartocdn.com/rastertiles/voyager/${z}/${x}/${y}.png`,
          `https://tile.openstreetmap.org/${z}/${x}/${y}.png`
        ];
      case "topo":
        return [
          `https://server.arcgisonline.com/ArcGIS/rest/services/World_Topo_Map/MapServer/tile/${z}/${y}/${x}`
        ];
      default:
        return [];
    }
  }

  async function fetchBlobWithTimeout(url, timeoutMs) {
    const ctrl = typeof AbortController !== "undefined" ? new AbortController() : null;
    const timer = ctrl ? setTimeout(() => ctrl.abort(), timeoutMs || 10000) : null;
    try {
      const res = await fetch(url, {
        method: "GET",
        mode: "cors",
        signal: ctrl ? ctrl.signal : undefined
      });
      if (!res.ok) throw new Error(`HTTP ${res.status}`);
      return await res.blob();
    } finally {
      if (timer) clearTimeout(timer);
    }
  }

  async function fetchCachedImageBitmap(cacheKey, urls, timeoutMs) {
    const now = Date.now();
    const cached = await idbCacheGet(cacheKey);
    const hasBlob = cached && cached.data instanceof Blob && cached.data.size > 0;
    const isFresh = hasBlob && (now - Number(cached.ts || 0)) <= IMG_DEM_TTL_MS;
    if (isFresh) {
      cacheStats.cache_hits += 1;
      void idbCacheTouch(cached);
      try {
        return await createImageBitmap(cached.data);
      } catch (_) {}
    }
    let lastErr = null;
    for (const url of urls) {
      try {
        cacheStats.network_fetches += 1;
        const blob = await fetchBlobWithTimeout(url, timeoutMs);
        void idbCachePut(cacheKey, "img", blob, blob.size);
        return await createImageBitmap(blob);
      } catch (err) {
        lastErr = err;
      }
    }
    // Offline stale fallback
    if (hasBlob) {
      cacheStats.cache_hits += 1;
      try {
        return await createImageBitmap(cached.data);
      } catch (_) {}
    }
    throw lastErr || new Error("Tile fetch failed");
  }

  function pushQueueItem(item) {
    if (readyQueue.length >= MAX_READY_QUEUE) {
      readyQueue.shift();
    }
    readyQueue.push(item);
  }

  return {
    getCacheStatsJson: () => JSON.stringify(cacheStats),
    clearPersistentCache: () => {
      cacheStats.imagery_tiles = 0;
      cacheStats.dem_tiles = 0;
      cacheStats.osm_tiles = 0;
      cacheStats.total_bytes = 0;
      cacheStats.cache_hits = 0;
      cacheStats.network_fetches = 0;
      writesSincePrune = 0;
      (async () => {
        const db = await openCacheDb();
        if (!db) return;
        try {
          const tx = db.transaction(CACHE_STORE_NAME, "readwrite");
          tx.objectStore(CACHE_STORE_NAME).clear();
        } catch (_) {}
      })();
      return true;
    },
    requestTile: (basemapId, z, x, y) => {
      const b = String(basemapId || "satellite");
      const zi = Number(z || 0);
      const xi = Number(x || 0);
      const yi = Number(y || 0);
      const key = `${b}/${zi}/${xi}/${yi}`;
      if (inFlightKeys.has(key)) return false;
      const urls = tileUrlList(b, zi, xi, yi);
      if (urls.length === 0) return false;
      inFlightKeys.add(key);

      (async () => {
        let bitmap = null;
        let labelBitmap = null;
        try {
          // Share satellite imagery cache seamlessly between Satellite and Hybrid modes
          const baseCacheKey = b === "hybrid"
            ? `img:satellite/${zi}/${xi}/${yi}`
            : `img:${b}/${zi}/${xi}/${yi}`;
          bitmap = await fetchCachedImageBitmap(baseCacheKey, urls, 10000);
          if (b === "hybrid") {
            try {
              const labelUrl = `https://a.basemaps.cartocdn.com/rastertiles/voyager_only_labels/${zi}/${xi}/${yi}.png`;
              labelBitmap = await fetchCachedImageBitmap(`img:labels/${zi}/${xi}/${yi}`, [labelUrl], 6000);
            } catch (_) {
              labelBitmap = null;
            }
          }
          const ctx = ensureCanvas();
          ctx.clearRect(0, 0, TILE_SIZE, TILE_SIZE);
          ctx.drawImage(bitmap, 0, 0, TILE_SIZE, TILE_SIZE);
          if (labelBitmap) {
            ctx.drawImage(labelBitmap, 0, 0, TILE_SIZE, TILE_SIZE);
          }
          const imgData = ctx.getImageData(0, 0, TILE_SIZE, TILE_SIZE);
          const rgba = new Uint8Array(imgData.data.buffer);
          pushQueueItem({
            basemap: b,
            z: zi,
            x: xi,
            y: yi,
            ok: true,
            width: TILE_SIZE,
            height: TILE_SIZE,
            rgba
          });
        } catch (_) {
          pushQueueItem({
            basemap: b,
            z: zi,
            x: xi,
            y: yi,
            ok: false,
            width: 0,
            height: 0,
            rgba: null
          });
        } finally {
          if (bitmap && typeof bitmap.close === "function") bitmap.close();
          if (labelBitmap && typeof labelBitmap.close === "function") labelBitmap.close();
          inFlightKeys.delete(key);
        }
      })();
      return true;
    },
    pollNextTileMetaJson: () => {
      if (readyQueue.length === 0) return "";
      const item = readyQueue.shift();
      lastBytes = item.rgba || new Uint8Array(0);
      return JSON.stringify({
        basemap: item.basemap,
        z: item.z,
        x: item.x,
        y: item.y,
        ok: Boolean(item.ok),
        width: item.width || 0,
        height: item.height || 0
      });
    },
    takeLastTileBytes: () => {
      const out = lastBytes;
      lastBytes = new Uint8Array(0);
      return out;
    },
    requestDemTile: (z, x, y) => {
      const zi = Number(z || 0);
      const xi = Number(x || 0);
      const yi = Number(y || 0);
      const key = `${zi}/${xi}/${yi}`;
      if (demInFlightKeys.has(key)) return false;
      demInFlightKeys.add(key);

      (async () => {
        let bitmap = null;
        const cacheKey = `dem:${key}`;
        const expectedLen = DEM_GRID_RES * DEM_GRID_RES;
        let cached = null;
        let hasCachedElevs = false;
        try {
          cached = await idbCacheGet(cacheKey);
          hasCachedElevs = Boolean(
            cached && cached.data && cached.data.byteLength === expectedLen * 4
          );
          const isFresh = hasCachedElevs && (Date.now() - Number(cached.ts || 0)) <= IMG_DEM_TTL_MS;
          if (isFresh) {
            cacheStats.cache_hits += 1;
            void idbCacheTouch(cached);
            const elevs = new Float32Array(cached.data.slice(0));
            if (demReadyQueue.length >= MAX_DEM_READY_QUEUE) demReadyQueue.shift();
            demReadyQueue.push({ z: zi, x: xi, y: yi, ok: true, grid_res: DEM_GRID_RES, elevs });
            return;
          }

          const url = `https://s3.amazonaws.com/elevation-tiles-prod/terrarium/${zi}/${xi}/${yi}.png`;
          cacheStats.network_fetches += 1;
          const blob = await fetchBlobWithTimeout(url, 10000);
          bitmap = await createImageBitmap(blob);
          const ctx = ensureCanvas();
          ctx.clearRect(0, 0, TILE_SIZE, TILE_SIZE);
          ctx.drawImage(bitmap, 0, 0, TILE_SIZE, TILE_SIZE);
          const data = ctx.getImageData(0, 0, TILE_SIZE, TILE_SIZE).data;
          const elevs = new Float32Array(expectedLen);
          const denom = DEM_GRID_RES - 1;
          for (let iy = 0; iy < DEM_GRID_RES; iy++) {
            const py = Math.min(TILE_SIZE - 1, Math.round((iy / denom) * (TILE_SIZE - 1)));
            for (let ix = 0; ix < DEM_GRID_RES; ix++) {
              const px = Math.min(TILE_SIZE - 1, Math.round((ix / denom) * (TILE_SIZE - 1)));
              const idx = (py * TILE_SIZE + px) * 4;
              const r = data[idx];
              const g = data[idx + 1];
              const b = data[idx + 2];
              elevs[iy * DEM_GRID_RES + ix] = (r * 256.0 + g + b / 256.0) - 32768.0;
            }
          }
          void idbCachePut(cacheKey, "dem", elevs.buffer.slice(0), elevs.byteLength);
          if (demReadyQueue.length >= MAX_DEM_READY_QUEUE) demReadyQueue.shift();
          demReadyQueue.push({ z: zi, x: xi, y: yi, ok: true, grid_res: DEM_GRID_RES, elevs });
        } catch (_) {
          if (hasCachedElevs) {
            cacheStats.cache_hits += 1;
            const elevs = new Float32Array(cached.data.slice(0));
            if (demReadyQueue.length >= MAX_DEM_READY_QUEUE) demReadyQueue.shift();
            demReadyQueue.push({ z: zi, x: xi, y: yi, ok: true, grid_res: DEM_GRID_RES, elevs });
          } else {
            if (demReadyQueue.length >= MAX_DEM_READY_QUEUE) demReadyQueue.shift();
            demReadyQueue.push({ z: zi, x: xi, y: yi, ok: false, grid_res: 0, elevs: null });
          }
        } finally {
          if (bitmap && typeof bitmap.close === "function") bitmap.close();
          demInFlightKeys.delete(key);
        }
      })();
      return true;
    },
    pollNextDemMetaJson: () => {
      if (demReadyQueue.length === 0) return "";
      const item = demReadyQueue.shift();
      lastDemElevs = item.elevs || new Float32Array(0);
      return JSON.stringify({
        z: item.z,
        x: item.x,
        y: item.y,
        ok: Boolean(item.ok),
        grid_res: item.grid_res || 0
      });
    },
    takeLastDemElevations: () => {
      const out = lastDemElevs;
      lastDemElevs = new Float32Array(0);
      return out;
    },
    requestOsmTile: (z, x, y, south, west, north, east) => {
      const zi = Number(z || 15);
      const xi = Number(x || 0);
      const yi = Number(y || 0);
      const key = `${zi}/${xi}/${yi}`;
      if (osmInFlightKeys.has(key)) return false;
      osmInFlightKeys.add(key);

      const cacheKey = `osm:${key}`;
      const s = Number(south).toFixed(6);
      const w = Number(west).toFixed(6);
      const n = Number(north).toFixed(6);
      const e = Number(east).toFixed(6);
      const ql = `[out:json][timeout:14];(way["building"](${s},${w},${n},${e});way["highway"~"^(motorway|trunk|primary|secondary|tertiary|residential|unclassified|service)"](${s},${w},${n},${e});way["waterway"~"^(river|canal|stream)"](${s},${w},${n},${e});way["natural"="water"](${s},${w},${n},${e}););out geom 650;`;
      const endpoints = [
        "https://overpass-api.de/api/interpreter",
        "https://overpass.kumi.systems/api/interpreter",
        "https://maps.mail.ru/osm/tools/overpass/api/interpreter"
      ];

      (async () => {
        let jsonText = "";
        let ok = false;
        const cached = await idbCacheGet(cacheKey);
        const hasCachedJson = Boolean(cached && typeof cached.data === "string" && cached.data.length > 0);
        const isFresh = hasCachedJson && (Date.now() - Number(cached.ts || 0)) <= OSM_TTL_MS;
        if (isFresh) {
          cacheStats.cache_hits += 1;
          void idbCacheTouch(cached);
          jsonText = cached.data;
          ok = true;
        } else {
          for (const ep of endpoints) {
            const ctrl = typeof AbortController !== "undefined" ? new AbortController() : null;
            const timer = ctrl ? setTimeout(() => ctrl.abort(), 15000) : null;
            try {
              cacheStats.network_fetches += 1;
              const body = new URLSearchParams({ data: ql }).toString();
              const res = await fetch(ep, {
                method: "POST",
                headers: { "Content-Type": "application/x-www-form-urlencoded;charset=UTF-8" },
                body,
                signal: ctrl ? ctrl.signal : undefined
              });
              if (!res.ok) throw new Error(`Overpass HTTP ${res.status}`);
              jsonText = await res.text();
              ok = true;
              void idbCachePut(cacheKey, "osm", jsonText, jsonText.length);
              break;
            } catch (_) {
              ok = false;
            } finally {
              if (timer) clearTimeout(timer);
            }
          }
          if (!ok && hasCachedJson) {
            cacheStats.cache_hits += 1;
            jsonText = cached.data;
            ok = true;
          }
        }
        if (osmReadyQueue.length >= MAX_OSM_READY_QUEUE) osmReadyQueue.shift();
        osmReadyQueue.push({ z: zi, x: xi, y: yi, ok, json: ok ? jsonText : "" });
        osmInFlightKeys.delete(key);
      })();
      return true;
    },
    pollNextOsmTileJson: () => {
      if (osmReadyQueue.length === 0) return "";
      const item = osmReadyQueue.shift();
      return JSON.stringify(item);
    }
  };
})();
})();
