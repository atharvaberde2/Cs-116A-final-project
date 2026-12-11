# Distributed Ray Tracing: Practical Pool Table Rendering in Rust
CS 116 A Final Project
Individual Project

## Project Overview

The objective of this project is to extend a Whitted Ray Tracer into a distributed Ray Tracer using Rust. A three-dimensional pool table scene is used to demonstrate complex rendering techniques such as smooth shading, jittered supersampling, soft shadows, thin-lens depth of field, and glossy reflections. 

## Implemented Techniques

- Pool table construction using Ray Tracing
- Triangle mesh Rendering
- Flat and Smooth Shading
- Rectangular area lights and soft shadows
- Jittered supersampling
- Thin-lens depth of field
- Cramers rule
- Barycentric coordinates
- Glossy reflections

## Build and Run

- Install Rust and Cargo: https://rustup.rs
- git clone https://github.com/atharvaberde2/Cs-116A-final-project.git
- cd CS-116A-final-project
- cargo build --release
- cargo run --release

## Course Lectures

The project builds on the following CS 116A lectures:
- Lecture 11: Meshes
- Lecture 12: Mesh Rendering
- Earlier lectures(Lectures 1-10)

## Source Code Technique Identification

- 'src/main.rs': Jittered supersampling, depth of field, glossy reflection, area lights, and soft shadows
- 'src/mesh.rs' : Cramer's rule for ray-triangle intersection, Smooth normals for sphere mesh, and barycentric interpolation of vertex normals for smooth shading. 
- 'src/pool_table.rs': This constructs a pool table scene with cushions, rails, pockets, and a floor. It also adds balls with different colors and materials. The scene is returned as a Scene object that can be used for rendering.
- 'src/scene.rs': scene intersection and closest hit detection using the hit method
- 'src/material.rs' : Material properties: diffuse color, specular color, phong coefficient, reflectivity, roughness.


## Sources

- R. L. Cook, T. Porter, and L. Carpenter. “Distributed Ray Tracing.” in ACM SIGGRAPH Computer Graphics, vol. 18, no. 3, pp. 138–144, 1984. https://doi.org/10.1145/800031.808590
- J. F. Blinn. “Models of Light Reflection for Computer Synthesized Pictures.” in ACM SIGGRAPH Computer Graphics, vol. 11, no. 2, pp. 190–198, 1977. https://doi.org/10.1145/563858.563893
- R. L. Cook. “Stochastic Sampling in Computer Graphics.” in ACM Transactions on Graphics, vol. 5, no. 1, pp. 51–72, 1986. https://dl.acm.org/doi/10.1145/7529.8927


## Rendered Images

### Hero Image  
![Hero Image](hero.png)

### Before Image             
![Before](before.png)

### After Image
![After](after.png)

### Bug Image
![Bug Image](bug_image.png)

This image was upside down because the image and camera coordinate systems have opposite vertical directions. To fix this, we do 1.0 - v to match vertical camera coordinates. 


## Demo Instructions
- Run cargo run --release
- Select Options 1-5 to enable or disable individual rendering effects
- Select Option 6 to create the scene using the selected rendering effects
- If depth of field enabled(Option 4), then choose focus target: Pool balls or backround rails
- Select option 7 to exit

## Performance Measurement
Resolution: 400x300
CPU: Intel Core Ultra 7 155H
Triangle Count: 264
Thread Count: 1
-All 5 rendering effects enabled

| Samples per pixel | Render time |
|---|---|
| 1 | 4.13 seconds |
| 4 | 28.97 seconds |
| 16 | 62.48 seconds |


## Scene Assets and Credits
All scene assets are created in Rust, including the pool table, balls, and other objects. Sphere mesh is generated using a custom sphere mesh generator, which uses triangular facets to approximate the surface of a sphere. The pool table and other objects are modeled using basic geometric shapes and transformations, all implemented in Rust.

## Poster and Video
[Poster](poster.pdf)

[Video](video.mp4)
