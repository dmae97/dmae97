"""Render the profile dial on a transparent background.

blender -b --factory-startup -P assets/src/dial.py -- <light|dark> <out> [samples] [frames]

With one frame, <out> is a PNG path. With more, it is a directory that receives
a seamless loop: one full turn of the dial, with tokens crossing the graph.
"""
import math
import sys

import bpy
from mathutils import Vector

theme, out, *rest = sys.argv[sys.argv.index("--") + 1 :]
samples = int(rest[0]) if rest else 256
frames = int(rest[1]) if len(rest) > 1 else 1
dark = theme == "dark"

bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene


def material(name, hex_color, metallic=0.0, roughness=0.5, coat=0.0):
    rgb = [int(hex_color[i : i + 2], 16) / 255 for i in (0, 2, 4)]
    linear = [c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4 for c in rgb]
    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    bsdf = next(n for n in mat.node_tree.nodes if n.type == "BSDF_PRINCIPLED")
    bsdf.inputs["Base Color"].default_value = (*linear, 1)
    bsdf.inputs["Metallic"].default_value = metallic
    bsdf.inputs["Roughness"].default_value = roughness
    bsdf.inputs["Coat Weight"].default_value = coat
    return mat


PLATE = material("plate", "2A2927" if dark else "EFE8D9", roughness=0.55)
INSET = material("inset", "1A1A19" if dark else "E2D9C5", roughness=0.7)
MARK = material("mark", "CFC5AF" if dark else "1C1C1C", roughness=0.6)
STEEL = material("steel", "D9D0BC" if dark else "1A1A1A", metallic=0.6, roughness=0.28)
BRASS = material("brass", "B8924A", metallic=1.0, roughness=0.26)
RED = material("red", "B8261F", roughness=0.25, coat=0.6)


def finish(obj, mat, bevel=0.0):
    obj.data.materials.append(mat)
    if bevel:
        mod = obj.modifiers.new("bevel", "BEVEL")
        mod.width, mod.segments, mod.limit_method = bevel, 4, "ANGLE"
    for poly in obj.data.polygons:
        poly.use_smooth = len(poly.vertices) <= 4
    return obj


def cylinder(radius, depth, loc, mat, bevel=0.0, vertices=192):
    bpy.ops.mesh.primitive_cylinder_add(radius=radius, depth=depth, location=loc, vertices=vertices)
    return finish(bpy.context.object, mat, bevel)


def sphere(radius, loc, mat):
    bpy.ops.mesh.primitive_uv_sphere_add(radius=radius, location=loc, segments=96, ring_count=48)
    return finish(bpy.context.object, mat)


def torus(major, minor, z, mat):
    bpy.ops.mesh.primitive_torus_add(
        major_radius=major, minor_radius=minor, location=(0, 0, z), major_segments=256, minor_segments=24
    )
    return finish(bpy.context.object, mat)


def rod(a, b, radius, mat):
    a, b = Vector(a), Vector(b)
    obj = cylinder(radius, (b - a).length, (a + b) / 2, mat, vertices=32)
    obj.rotation_mode = "QUATERNION"
    obj.rotation_quaternion = (b - a).to_track_quat("Z", "Y")
    return obj


def tick(angle, radius, length, width, z, mat):
    bpy.ops.mesh.primitive_cube_add(size=1, location=(radius * math.cos(angle), radius * math.sin(angle), z))
    obj = bpy.context.object
    obj.scale = (length, width, 0.012)
    obj.rotation_euler.z = angle
    return finish(obj, mat)


# Plate: stepped disc with an engraved scale.
cylinder(3.30, 0.30, (0, 0, 0.15), PLATE, bevel=0.06)
cylinder(2.72, 0.06, (0, 0, 0.31), INSET, bevel=0.02)
torus(2.72, 0.022, 0.335, BRASS)
for i in range(120):
    major = i % 10 == 0
    tick(math.tau * i / 120, 3.08 if major else 3.12, 0.20 if major else 0.10, 0.022 if major else 0.012, 0.302, MARK)
for i in range(72):
    tick(math.tau * i / 72, 1.95, 0.016, 0.085, 0.342, MARK)

# Six stations, as in the AdaptOrch mark, on pins of rising height.
# Viewed as a graph: 0 -> {1, 5} -> {2, 4} -> 3, with one cross edge 1 -> 4.
heights = [1.55, 1.20, 0.85, 0.62, 0.85, 1.20]
nodes = []
for i, z in enumerate(heights):
    angle = math.pi / 2 - math.tau * i / 6
    x, y = 1.95 * math.cos(angle), 1.95 * math.sin(angle)
    nodes.append((x, y, z))
    cylinder(0.17, 0.07, (x, y, 0.37), BRASS, bevel=0.015, vertices=96)
    rod((x, y, 0.34), (x, y, z), 0.032, BRASS)
    sphere(0.215, (x, y, z), RED if i == 0 else STEEL)
for a, b in [(0, 1), (0, 5), (1, 2), (5, 4), (2, 3), (4, 3), (1, 4)]:
    rod(nodes[a], nodes[b], 0.026, STEEL)

# Hub and pointer.
cylinder(0.62, 0.10, (0, 0, 0.38), BRASS, bevel=0.025)
cylinder(0.50, 0.12, (0, 0, 0.47), PLATE, bevel=0.03)
sphere(0.36, (0, 0, 0.72), STEEL)
rod((0, 0, 0.72), nodes[0], 0.045, RED)

# Everything built so far turns with the dial; the floor, lights and camera do not.
root = bpy.data.objects.new("root", None)
for obj in list(scene.collection.all_objects):
    obj.parent = root
scene.collection.objects.link(root)

# Shadow catcher.
bpy.ops.mesh.primitive_plane_add(size=60)
bpy.context.object.is_shadow_catcher = True


def area(loc, energy, size, color=(1, 1, 1)):
    light = bpy.data.lights.new("area", "AREA")
    light.energy, light.size, light.color = energy, size, color
    obj = bpy.data.objects.new("area", light)
    obj.location = loc
    obj.rotation_euler = (-Vector(loc)).to_track_quat("-Z", "Y").to_euler()
    scene.collection.objects.link(obj)


area((-5.5, 4.0, 7.5), 620 if dark else 520, 2.6, (1.0, 0.96, 0.90))
area((6.5, -2.0, 5.0), 190 if dark else 130, 5.0, (0.93, 0.96, 1.0))
area((0.5, 8.0, 3.0), 330 if dark else 110, 3.0)

world = bpy.data.worlds.new("world")
world.use_nodes = True
bg = next(n for n in world.node_tree.nodes if n.type == "BACKGROUND")
bg.inputs["Color"].default_value = (1.0, 0.98, 0.95, 1)
bg.inputs["Strength"].default_value = 0.22 if dark else 0.42
scene.world = world

cam = bpy.data.cameras.new("cam")
cam.lens = 85
cam_obj = bpy.data.objects.new("cam", cam)
cam_obj.location = (4.4, -13.6, 12.2)
target = Vector((0.0, 0.0, 0.42))
cam_obj.rotation_euler = (target - cam_obj.location).to_track_quat("-Z", "Y").to_euler()
scene.collection.objects.link(cam_obj)
scene.camera = cam_obj

scene.render.engine = "CYCLES"
scene.cycles.samples = samples
scene.cycles.use_denoising = True
try:
    prefs = bpy.context.preferences.addons["cycles"].preferences
    prefs.compute_device_type = "METAL"
    prefs.get_devices()
    for device in prefs.devices:
        device.use = True
    scene.cycles.device = "GPU"
except (KeyError, TypeError):
    pass  # CPU render gives the same image, slower.
scene.render.film_transparent = True
scene.render.resolution_x = scene.render.resolution_y = 1100 if frames == 1 else 650
scene.render.image_settings.file_format = "PNG"
scene.render.image_settings.color_mode = "RGBA"
scene.view_settings.view_transform = "Standard"
scene.render.use_persistent_data = True

if frames == 1:
    scene.render.filepath = out
    bpy.ops.render.render(write_still=True)
    sys.exit()

PATHS = [(0, 1, 2, 3), (0, 5, 4, 3), (0, 1, 4, 3)]
tokens = [sphere(0.085, nodes[0], RED) for _ in PATHS]
for token in tokens:
    token.parent = root


def along(path, t):
    """Point at t in [0, 1] on the polyline through the path's nodes."""
    leg = min(int(t * (len(path) - 1)), len(path) - 2)
    a, b = Vector(nodes[path[leg]]), Vector(nodes[path[leg + 1]])
    return a.lerp(b, t * (len(path) - 1) - leg)


for frame in range(frames):
    phase = frame / frames
    root.rotation_euler.z = math.tau * phase
    for i, (token, path) in enumerate(zip(tokens, PATHS)):
        token.location = along(path, (phase * 3 + i / len(PATHS)) % 1)
    scene.render.filepath = f"{out}/{frame:03d}.png"
    bpy.ops.render.render(write_still=True)
