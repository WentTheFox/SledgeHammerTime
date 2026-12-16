/**
 * Generates resources/data/timezone-map.json, the map used by the graphical timezone selector.
 *
 * The boundaries come from timezone-boundary-builder (https://github.com/evansiroky/timezone-boundary-builder). Pass one of:
 *
 *   --release <file>  A release GeoJSON, e.g. `timezones.geojson` from `timezones.geojson.zip`
 *   --geo-tz <dir>    The `data` folder of the `geo-tz` npm package, which ships the same release in a quadtree-indexed form
 *
 * The heavy geometry work (merging, projecting, simplifying, building the topology) is done by mapshaper, which is run through
 * `pnpm dlx` so it doesn't have to be a dependency of the project:
 *
 *   pnpm generate-timezone-map --release ~/Downloads/timezones.geojson
 */
import { execFileSync } from 'child_process';
import { promises as fs } from 'fs';
import geobuf from 'geobuf';
import os from 'os';
import path from 'path';
import Pbf from 'pbf';

/* eslint-disable no-console */

const MAPSHAPER = 'mapshaper@0.8.14';
// Antarctica is cut off below this latitude: it would take up a lot of space for a handful of research stations
const SOUTH_LIMIT = -60;
const NORTH_LIMIT = 84;
// Robinson projection, a good compromise for a world map that is mainly used to find a place
const PROJECTION = '+proj=robin';
// The share of points kept, enough detail for zooming in a few times while keeping the file small
const SIMPLIFY = '3%';
const QUANTIZATION = 20000;
// Width of the map in SVG user units, the height follows from the projection
const VIEWBOX_WIDTH = 1000;

const outputPath = path.join(import.meta.dirname, '..', 'resources', 'data', 'timezone-map.json');

interface Feature {
  type: 'Feature';
  properties: { tzid: string };
  geometry: unknown;
}

interface GeoTzIndex {
  timezones: string[];
  lookup: QuadNode;
}

type QuadNode = undefined | number[] | { pos: number; len: number } | { a?: QuadNode; b?: QuadNode; c?: QuadNode; d?: QuadNode };

/**
 * geo-tz splits the world into a quadtree: a leaf is either a list of timezones covering the whole cell, or the position of the
 * clipped boundaries in the geo.dat file. The pieces are put back together by mapshaper's dissolve.
 */
const readGeoTz = async (dataDir: string): Promise<Feature[]> => {
  const product = 'timezones.geojson';
  const index = JSON.parse(await fs.readFile(path.join(dataDir, `${product}.index.json`), 'utf8')) as GeoTzIndex;
  const dat = await fs.readFile(path.join(dataDir, `${product}.geo.dat`));
  const features: Feature[] = [];
  const walk = (node: QuadNode, top: number, bottom: number, left: number, right: number) => {
    if (!node) return;
    if (Array.isArray(node)) {
      features.push({
        type: 'Feature',
        properties: { tzid: index.timezones[node[0]] },
        geometry: {
          type: 'Polygon',
          coordinates: [[[left, bottom], [right, bottom], [right, top], [left, top], [left, bottom]]],
        },
      });
      return;
    }
    if ('pos' in node) {
      const collection = geobuf.decode(new Pbf(dat.subarray(node.pos, node.pos + node.len))) as { features: Feature[] };
      for (const feature of collection.features) {
        features.push({ type: 'Feature', properties: { tzid: feature.properties.tzid }, geometry: feature.geometry });
      }
      return;
    }
    const midLat = (top + bottom) / 2;
    const midLon = (left + right) / 2;
    walk(node.a, top, midLat, midLon, right);
    walk(node.b, top, midLat, left, midLon);
    walk(node.c, midLat, bottom, left, midLon);
    walk(node.d, midLat, bottom, midLon, right);
  };
  walk(index.lookup, 90, -90, -180, 180);
  return features;
};

interface Topology {
  transform: { scale: [number, number]; translate: [number, number] };
  arcs: [number, number][][];
  objects: Record<string, { geometries: { type: string | null; arcs?: unknown; properties: { tzid: string } }[] }>;
}

void (async () => {
  const args = process.argv.slice(2);
  const releaseIndex = args.indexOf('--release');
  const geoTzIndex = args.indexOf('--geo-tz');
  const workDir = await fs.mkdtemp(path.join(os.tmpdir(), 'timezone-map-'));
  try {
    let inputPath: string;
    if (releaseIndex !== -1 && args[releaseIndex + 1]) {
      inputPath = path.resolve(args[releaseIndex + 1]);
    } else if (geoTzIndex !== -1 && args[geoTzIndex + 1]) {
      const features = await readGeoTz(path.resolve(args[geoTzIndex + 1]));
      inputPath = path.join(workDir, 'input.json');
      await fs.writeFile(inputPath, JSON.stringify({ type: 'FeatureCollection', features }));
      console.log(`Read ${features.length} pieces from geo-tz`);
    } else {
      console.error('Usage: pnpm generate-timezone-map --release <timezones.geojson> | --geo-tz <geo-tz data folder>');
      process.exit(1);
    }

    const topologyPath = path.join(workDir, 'topology.json');
    execFileSync('pnpm', [
      'dlx', MAPSHAPER,
      '-i', inputPath, 'snap',
      '-dissolve', 'tzid',
      '-clip', `bbox=-180,${SOUTH_LIMIT},180,${NORTH_LIMIT}`,
      '-proj', PROJECTION,
      '-simplify', SIMPLIFY, 'keep-shapes', 'planar',
      '-clean',
      '-filter-fields', 'tzid',
      '-rename-layers', 'zones',
      '-o', 'format=topojson', `quantization=${QUANTIZATION}`, topologyPath,
    ], { stdio: 'inherit', env: { ...process.env, NODE_OPTIONS: '--max-old-space-size=6144' } });

    const topology = JSON.parse(await fs.readFile(topologyPath, 'utf8')) as Topology;

    // Find the extent of the quantized coordinates, so the transform can map them straight to SVG user units
    let minX = Infinity, minY = Infinity, maxX = -Infinity, maxY = -Infinity;
    for (const arc of topology.arcs) {
      let x = 0, y = 0;
      for (const [dx, dy] of arc) {
        x += dx;
        y += dy;
        minX = Math.min(minX, x);
        maxX = Math.max(maxX, x);
        minY = Math.min(minY, y);
        maxY = Math.max(maxY, y);
      }
    }
    const [sx, sy] = topology.transform.scale;
    const projectedWidth = (maxX - minX) * sx;
    const projectedHeight = (maxY - minY) * sy;
    const k = VIEWBOX_WIDTH / projectedWidth;
    const height = Math.round(projectedHeight * k * 100) / 100;

    const zones = topology.objects.zones.geometries
      .filter(geometry => geometry.type !== null)
      .map(geometry => [geometry.properties.tzid, geometry.type === 'MultiPolygon' ? 1 : 0, geometry.arcs])
      .sort((a, b) => String(a[0]).localeCompare(String(b[0])));

    const output = {
      source: 'timezone-boundary-builder',
      width: VIEWBOX_WIDTH,
      height,
      // SVG coordinates are x = qx * scale[0] + translate[0], y = qy * scale[1] + translate[1] (the y axis is flipped)
      transform: {
        scale: [sx * k, -sy * k],
        translate: [-minX * sx * k, maxY * sy * k],
      },
      arcs: topology.arcs,
      // [tzid, 0 for Polygon or 1 for MultiPolygon, arc indexes]
      zones,
    };

    await fs.mkdir(path.dirname(outputPath), { recursive: true });
    await fs.writeFile(outputPath, JSON.stringify(output));
    const size = (await fs.stat(outputPath)).size;
    console.log(`Wrote ${zones.length} zones to ${path.relative(process.cwd(), outputPath)} (${Math.round(size / 1024)} KiB)`);
  } finally {
    await fs.rm(workDir, { recursive: true, force: true });
  }
})();
