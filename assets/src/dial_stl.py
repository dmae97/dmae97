"""Print a low-poly dial as ASCII STL, small enough to sit in a Markdown code block.

python3 assets/src/dial_stl.py > dial.stl
"""
import math

HEIGHTS = [1.55, 1.20, 0.85, 0.62, 0.85, 1.20]
EDGES = [(0, 1), (0, 5), (1, 2), (5, 4), (2, 3), (4, 3), (1, 4)]
triangles = []


def add(a, b):
    return tuple(p + q for p, q in zip(a, b))


def scale(a, k):
    return tuple(p * k for p in a)


def cross(a, b):
    return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])


def unit(a):
    return scale(a, 1 / math.hypot(*a))


def prism(a, b, radius, sides):
    """Closed prism from a to b, faces wound outwards."""
    axis = unit(add(b, scale(a, -1)))
    u = unit(cross(axis, (0, 0, 1) if abs(axis[2]) < 0.9 else (1, 0, 0)))
    v = cross(axis, u)
    ring = [
        scale(add(scale(u, math.cos(t)), scale(v, math.sin(t))), radius)
        for t in (math.tau * i / sides for i in range(sides))
    ]
    for p, q in zip(ring, ring[1:] + ring[:1]):
        triangles.extend(
            [
                (add(a, p), add(a, q), add(b, q)),
                (add(a, p), add(b, q), add(b, p)),
                (a, add(a, q), add(a, p)),
                (b, add(b, p), add(b, q)),
            ]
        )


def ball(center, radius, sides=8, rings=4):
    def point(i, j):
        polar, turn = math.pi * i / rings, math.tau * j / sides
        r = math.sin(polar)
        return add(center, scale((r * math.cos(turn), r * math.sin(turn), math.cos(polar)), radius))

    for i in range(rings):
        for j in range(sides):
            a, b, c, d = point(i, j), point(i + 1, j), point(i + 1, j + 1), point(i, j + 1)
            if i < rings - 1:
                triangles.append((a, b, c))
            if i > 0:
                triangles.append((a, c, d))


nodes = []
for i, z in enumerate(HEIGHTS):
    angle = math.pi / 2 - math.tau * i / 6
    nodes.append((1.95 * math.cos(angle), 1.95 * math.sin(angle), z))

prism((0, 0, 0), (0, 0, 0.30), 3.3, 36)
prism((0, 0, 0.28), (0, 0, 0.44), 0.62, 16)
ball((0, 0, 0.72), 0.36)
prism((0, 0, 0.72), nodes[0], 0.05, 4)
for x, y, z in nodes:
    prism((x, y, 0.28), (x, y, z), 0.04, 4)
    ball((x, y, z), 0.215)
for a, b in EDGES:
    prism(nodes[a], nodes[b], 0.035, 4)


def number(c):
    return f"{round(c, 2) + 0.0:g}"


print("solid dial")
for triangle in triangles:
    # GitHub's viewer lights the model from these normals; zeros render black.
    a, b, c = triangle
    normal = unit(cross(add(b, scale(a, -1)), add(c, scale(a, -1))))
    print("facet normal", *(number(n) for n in normal))
    print("outer loop")
    for vertex in triangle:
        print("vertex", *(number(c) for c in vertex))
    print("endloop\nendfacet")
print("endsolid dial")
