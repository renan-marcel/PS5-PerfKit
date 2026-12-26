# Comparação dos cenários

Esquema `ps5vk-benchmark-2`. Tempos em milissegundos, medianas dos quadros medidos de todas as repetições. A primeira criação lê arquivos e compila pipelines; as seguintes encontram os caches quentes. As sementes são fixas: os números aleatórios dependem só do pixel e do quadro.

| Aparelho | Firmware | GPU | Commits (amostras / camada) | Tela | Aquecimento + quadros x repetições | Falta na GPU |
| --- | --- | --- | --- | --- | --- | --- |
| PS5 Fat | não informado | PlayStation 5 GPU (RADV NAVI21), driver 0x6802000, Vulkan 1.4.354 | 0929a32f / 67563915 | 3840x2160 | 0 + 64 x 3, 120 + 600 x 3 | nada |
| PS5 Slim | não medido | | | | | |
| PS5 Pro | não medido | | | | | |
| llvmpipe (LLVM 19.1.7, 256 bits) | não informado | llvmpipe (LLVM 19.1.7, 256 bits), driver 0x1, Vulkan 1.4.305 | 733db8c4 / 67563915 | 1920x1080 | 0 + 64 x 3, 2 + 6 x 3 | nada |

## Laboratórios

| Cenário | Aparelho | GPU | Quadro (p50 / p99) | Primeira criação | Criação seguinte | Memória (MB) | O que rodou |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `memorystress` | PS5 Fat | 0,14 | 16,68 / 16,73 | 6 | 2 | 43 | own_allocations = 192; own_create_ns = 9502; shared_allocations = 3; shared_create_ns = 2820 |
| `memorystress` | PS5 Slim | não medido |  |  |  |  |  |
| `memorystress` | PS5 Pro | não medido |  |  |  |  |  |
| `memorystress` | llvmpipe (LLVM 19.1.7, 256 bits) | 10,82 | 15,00 / 37,96 | 338 | 218 | 27 |  |
| `texturecompression.load` | PS5 Fat | 0,75 | 16,68 / 16,73 | 48 | 29 | 52 |  |
| `texturecompression.load` | PS5 Slim | não medido |  |  |  |  |  |
| `texturecompression.load` | PS5 Pro | não medido |  |  |  |  |  |
| `texturecompression.load` | llvmpipe (LLVM 19.1.7, 256 bits) | 2058,85 | 2056,68 / 2249,28 | 925 | 277 | 25 |  |
| `pipelinecache` | PS5 Fat | 0,30 | 16,68 / 16,73 | 4 | 2 | 43 | again_ns = 1475333; demand_first_frame_ns = 16666708; demand_ns = 2033181; demand_p99_ns = 16714739; empty_ns = 1512621; file_read_ns = 404055 |
| `pipelinecache` | PS5 Slim | não medido |  |  |  |  |  |
| `pipelinecache` | PS5 Pro | não medido |  |  |  |  |  |
| `pipelinecache` | llvmpipe (LLVM 19.1.7, 256 bits) | 13,95 | 36,94 / 203,99 | 240 | 228 | 18 | again_ns = 108180100; empty_ns = 118383200; stored_ns = 130267800; warm_ns = 124808600 |
| `multithreadrecording.alone` | PS5 Fat | 0,22 | 16,68 / 16,74 | 2 | 2 | 51 | one_gpu_ns = 89680; one_record_ns = 328921; one_wait_ns = 19566; primary_gpu_ns = 89440; primary_record_ns = 314007; primary_wait_ns = 1283 |
| `multithreadrecording.alone` | PS5 Slim | não medido |  |  |  |  |  |
| `multithreadrecording.alone` | PS5 Pro | não medido |  |  |  |  |  |
| `multithreadrecording.alone` | llvmpipe (LLVM 19.1.7, 256 bits) | 37,84 | 40,16 / 74,00 | 236 | 239 | 25 | threads = 0 |
| `multithreadrecording` | PS5 Fat | 0,22 | 16,68 / 16,83 | 3 | 3 | 51 | eight_gpu_ns = 275440; eight_record_ns = 173922; eight_wait_ns = 77700; four_gpu_ns = 175320; four_record_ns = 248334; four_wait_ns = 97826 |
| `multithreadrecording` | PS5 Slim | não medido |  |  |  |  |  |
| `multithreadrecording` | PS5 Pro | não medido |  |  |  |  |  |
| `multithreadrecording` | llvmpipe (LLVM 19.1.7, 256 bits) | 31,39 | 32,00 / 36,98 | 220 | 221 | 25 | threads = 8 |
| `freezediagnostic` | PS5 Fat | 0,14 | 16,68 / 16,73 | 2 | 2 | 44 | stops = 0 |
| `freezediagnostic` | PS5 Slim | não medido |  |  |  |  |  |
| `freezediagnostic` | PS5 Pro | não medido |  |  |  |  |  |
| `freezediagnostic` | llvmpipe (LLVM 19.1.7, 256 bits) | 12,09 | 13,26 / 27,99 | 232 | 230 | 18 | stops = 1 |
| `framepacing` | PS5 Fat | 0,13 | 16,67 / 25,00 | 2 | 2 | 43 | lost_30 = 0; lost_40 = 0; lost_60 = 0; p99_30_ns = 33334138; p99_40_ns = 25000784; p99_60_ns = 16667430 |
| `framepacing` | PS5 Slim | não medido |  |  |  |  |  |
| `framepacing` | PS5 Pro | não medido |  |  |  |  |  |
| `framepacing` | llvmpipe (LLVM 19.1.7, 256 bits) | 11,11 | 32,29 / 55,00 | 235 | 227 | 18 |  |
| `descriptorbenchmark` | PS5 Fat | 0,19 | 16,68 / 16,80 | 9 | 9 | 51 | address_gpu_ns = 50120; address_record_ns = 186591; address_write_ns = 4732; constants_gpu_ns = 55240; constants_record_ns = 175766; constants_write_ns = 962 |
| `descriptorbenchmark` | PS5 Slim | não medido |  |  |  |  |  |
| `descriptorbenchmark` | PS5 Pro | não medido |  |  |  |  |  |
| `descriptorbenchmark` | llvmpipe (LLVM 19.1.7, 256 bits) | 17,98 | 20,37 / 28,00 | 235 | 234 | 25 | draws = 2000 |
| `descriptorbenchmark.each` | PS5 Fat | 0,19 | 16,68 / 16,78 | 9 | 9 | 51 | address_gpu_ns = 50040; address_record_ns = 186191; address_write_ns = 4731; constants_gpu_ns = 55240; constants_record_ns = 175607; constants_write_ns = 962 |
| `descriptorbenchmark.each` | PS5 Slim | não medido |  |  |  |  |  |
| `descriptorbenchmark.each` | PS5 Pro | não medido |  |  |  |  |  |
| `descriptorbenchmark.each` | llvmpipe (LLVM 19.1.7, 256 bits) | 20,75 | 23,41 / 35,68 | 248 | 262 | 25 | draws = 2000 |
| `geometrybenchmark` | PS5 Fat | 0,17 | 16,68 / 16,73 | 5 | 4 | 53 | buffer_cpu_ns = 5372; buffer_gpu_ns = 23000; buffer_triangles = 51200; compute_chooses_cpu_ns = 6174; compute_chooses_gpu_ns = 24720; compute_chooses_triangles = 7426 |
| `geometrybenchmark` | PS5 Slim | não medido |  |  |  |  |  |
| `geometrybenchmark` | PS5 Pro | não medido |  |  |  |  |  |
| `geometrybenchmark` | llvmpipe (LLVM 19.1.7, 256 bits) | 30,53 | 34,02 / 46,02 | 280 | 252 | 27 | domes = 400 |
| `geometrybenchmark.many` | PS5 Fat | 0,53 | 16,68 / 16,73 | 4 | 4 | 53 | buffer_cpu_ns = 5052; buffer_gpu_ns = 359880; buffer_triangles = 524288; compute_chooses_cpu_ns = 5854; compute_chooses_gpu_ns = 40200; compute_chooses_triangles = 67234 |
| `geometrybenchmark.many` | PS5 Slim | não medido |  |  |  |  |  |
| `geometrybenchmark.many` | PS5 Pro | não medido |  |  |  |  |  |
| `geometrybenchmark.many` | llvmpipe (LLVM 19.1.7, 256 bits) | 133,70 | 136,98 / 166,00 | 278 | 258 | 27 | domes = 4096 |

## Gráficos

| Cenário | Aparelho | GPU | Quadro (p50 / p99) | Primeira criação | Criação seguinte | Memória (MB) | O que rodou |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `computecullandlod` | PS5 Fat | 0,63 | 16,68 / 16,73 | 35 | 34 | 64 | culling; dropped rocks = 0; level 1 = 1; level 2 = 6; level 3 = 100; level 4 = 1211; level 5 = 15295 |
| `computecullandlod` | PS5 Slim | não medido |  |  |  |  |  |
| `computecullandlod` | PS5 Pro | não medido |  |  |  |  |  |
| `computecullandlod` | llvmpipe (LLVM 19.1.7, 256 bits) | 116,69 | 122,33 / 157,98 | 136 | 77 | 39 | culling; dropped rocks = 0; level 1 = 0; level 2 = 8; level 3 = 101; level 4 = 1224; level 5 = 15262 |
| `hizocclusion` | PS5 Fat | 1,23 | 16,68 / 16,73 | 4 | 4 | 65 | nothing hidden; boxes = 404; hidden boxes = 11942; hidden trees = 5801; trees = 143 |
| `hizocclusion` | PS5 Slim | não medido |  |  |  |  |  |
| `hizocclusion` | PS5 Pro | não medido |  |  |  |  |  |
| `hizocclusion` | llvmpipe (LLVM 19.1.7, 256 bits) | 103,91 | 108,96 / 132,17 | 573 | 34 | 38 | nothing hidden; boxes = 480; hidden boxes = 13576; hidden trees = 6601; trees = 157 |
| `shadowmappingcascade` | PS5 Fat | 1,58 | 16,68 / 16,73 | 8 | 8 | 126 | 2048x2048 |
| `shadowmappingcascade` | PS5 Slim | não medido |  |  |  |  |  |
| `shadowmappingcascade` | PS5 Pro | não medido |  |  |  |  |  |
| `shadowmappingcascade` | llvmpipe (LLVM 19.1.7, 256 bits) | 190,20 | 192,01 / 226,96 | 180 | 26 | 100 | 2048x2048 |
| `volumetriclighting` | PS5 Fat | 2,47 | 16,68 / 16,73 | 142 | 19 | 209 | dust |
| `volumetriclighting` | PS5 Slim | não medido |  |  |  |  |  |
| `volumetriclighting` | PS5 Pro | não medido |  |  |  |  |  |
| `volumetriclighting` | llvmpipe (LLVM 19.1.7, 256 bits) | 244,22 | 233,82 / 363,03 | 193 | 55 | 85 | dust |
| `terraintessellation` | PS5 Fat | 1,87 | 16,68 / 16,73 | 5 | 4 | 54 | tessellation |
| `terraintessellation` | PS5 Slim | não medido |  |  |  |  |  |
| `terraintessellation` | PS5 Pro | não medido |  |  |  |  |  |
| `terraintessellation` | llvmpipe (LLVM 19.1.7, 256 bits) | 272,59 | 265,67 / 398,90 | 372 | 154 | 29 | tessellation |
| `computecloth` | PS5 Fat | 0,92 | 16,68 / 16,73 | 3 | 3 | 61 | 64x64 |
| `computecloth` | PS5 Slim | não medido |  |  |  |  |  |
| `computecloth` | PS5 Pro | não medido |  |  |  |  |  |
| `computecloth` | llvmpipe (LLVM 19.1.7, 256 bits) | 83,07 | 85,27 / 109,17 | 54 | 54 | 36 | 64x64 |
| `water` | PS5 Fat | 1,84 | 16,68 / 16,73 | 48 | 48 | 102 | full pictures |
| `water` | PS5 Slim | não medido |  |  |  |  |  |
| `water` | PS5 Pro | não medido |  |  |  |  |  |
| `water` | llvmpipe (LLVM 19.1.7, 256 bits) | 205,90 | 213,96 / 328,17 | 125 | 109 | 78 | full pictures |
| `temporalupscale` | PS5 Fat | 2,01 | 16,68 / 16,73 | 12 | 11 | 266 | 1080 lines, many frames |
| `temporalupscale` | PS5 Slim | não medido |  |  |  |  |  |
| `temporalupscale` | PS5 Pro | não medido |  |  |  |  |  |
| `temporalupscale` | llvmpipe (LLVM 19.1.7, 256 bits) | 220,18 | 234,74 / 326,97 | 80 | 56 | 91 | 1080 lines, many frames |
| `temporalupscale.native` | PS5 Fat | 1,23 | 16,68 / 16,73 | 11 | 11 | 455 | real 4K |
| `temporalupscale.native` | PS5 Slim | não medido |  |  |  |  |  |
| `temporalupscale.native` | PS5 Pro | não medido |  |  |  |  |  |
| `temporalupscale.native` | llvmpipe (LLVM 19.1.7, 256 bits) | 125,13 | 127,17 / 161,83 | 73 | 65 | 139 | real 4K |

## Ray query, pipeline e formas por fórmula

| Cenário | Aparelho | GPU | Quadro (p50 / p99) | Primeira criação | Criação seguinte | Memória (MB) | O que rodou |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `raytracingshadows.query` | PS5 Fat | 1,57 | 16,68 / 16,73 | 8 | 5 | 112 | ray queries; rays_per_pixel = 1 |
| `raytracingshadows.query` | PS5 Slim | não medido |  |  |  |  |  |
| `raytracingshadows.query` | PS5 Pro | não medido |  |  |  |  |  |
| `raytracingshadows.query` | llvmpipe (LLVM 19.1.7, 256 bits) | 380,94 | 383,01 / 549,34 | 53 | 31 | 84 | ray queries; rays_per_pixel = 1 |
| `raytracingshadows` | PS5 Fat | 1,56 | 16,68 / 16,73 | 5 | 5 | 112 | a ray tracing pipeline; rays_per_pixel = 1 |
| `raytracingshadows` | PS5 Slim | não medido |  |  |  |  |  |
| `raytracingshadows` | PS5 Pro | não medido |  |  |  |  |  |
| `raytracingshadows` | llvmpipe (LLVM 19.1.7, 256 bits) | 356,75 | 372,96 / 508,37 | 42 | 27 | 84 | a ray tracing pipeline; rays_per_pixel = 1 |
| `raytracingreflections.query` | PS5 Fat | 1,78 | 16,68 / 16,73 | 220 | 17 | 271 | ray queries; bounces = 1; lines = 540; rays_per_pixel = 1 |
| `raytracingreflections.query` | PS5 Slim | não medido |  |  |  |  |  |
| `raytracingreflections.query` | PS5 Pro | não medido |  |  |  |  |  |
| `raytracingreflections.query` | llvmpipe (LLVM 19.1.7, 256 bits) | 225,11 | 225,75 / 273,27 | 224 | 104 | 244 | ray queries; bounces = 1; lines = 540; rays_per_pixel = 1 |
| `raytracingreflections` | PS5 Fat | 1,79 | 16,68 / 16,73 | 17 | 17 | 271 | a ray tracing pipeline; bounces = 1; lines = 540; rays_per_pixel = 1 |
| `raytracingreflections` | PS5 Slim | não medido |  |  |  |  |  |
| `raytracingreflections` | PS5 Pro | não medido |  |  |  |  |  |
| `raytracingreflections` | llvmpipe (LLVM 19.1.7, 256 bits) | 238,06 | 242,24 / 268,79 | 110 | 103 | 244 | a ray tracing pipeline; bounces = 1; lines = 540; rays_per_pixel = 1 |
| `raytracingprocedural` | PS5 Fat | 0,77 | 16,68 / 16,73 | 9 | 10 | 65 | formulas; objects = 512 |
| `raytracingprocedural` | PS5 Slim | não medido |  |  |  |  |  |
| `raytracingprocedural` | PS5 Pro | não medido |  |  |  |  |  |
| `raytracingprocedural` | llvmpipe (LLVM 19.1.7, 256 bits) | 316,90 | 320,83 / 492,98 | 78 | 26 | 38 | formulas; objects = 512 |
| `raytracingprocedural.triangles` | PS5 Fat | 0,88 | 16,68 / 16,73 | 9 | 9 | 65 | triangles; objects = 512 |
| `raytracingprocedural.triangles` | PS5 Slim | não medido |  |  |  |  |  |
| `raytracingprocedural.triangles` | PS5 Pro | não medido |  |  |  |  |  |
| `raytracingprocedural.triangles` | llvmpipe (LLVM 19.1.7, 256 bits) | 520,31 | 444,87 / 685,75 | 27 | 28 | 38 | triangles; objects = 512 |

## Cena dos raios (BLAS e TLAS)

| Cenário | Aparelho | GPU | Quadro (p50 / p99) | Primeira criação | Criação seguinte | Memória (MB) | O que rodou |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `raytracingdynamic.two` | PS5 Fat | 1,44 | 16,68 / 16,73 | 9 | 9 | 66 | new scenes; objects = 2 |
| `raytracingdynamic.two` | PS5 Slim | não medido |  |  |  |  |  |
| `raytracingdynamic.two` | PS5 Pro | não medido |  |  |  |  |  |
| `raytracingdynamic.two` | llvmpipe (LLVM 19.1.7, 256 bits) | 606,24 | 622,42 / 1000,88 | 19 | 27 | 36 | new scenes; objects = 2 |
| `raytracingdynamic.twoupdate` | PS5 Fat | 1,28 | 16,68 / 16,73 | 8 | 8 | 66 | updates; objects = 2 |
| `raytracingdynamic.twoupdate` | PS5 Slim | não medido |  |  |  |  |  |
| `raytracingdynamic.twoupdate` | PS5 Pro | não medido |  |  |  |  |  |
| `raytracingdynamic.twoupdate` | llvmpipe (LLVM 19.1.7, 256 bits) | 614,58 | 619,32 / 833,59 | 25 | 20 | 36 | updates; objects = 2 |
| `raytracingdynamic` | PS5 Fat | 1,73 | 16,68 / 16,73 | 9 | 8 | 66 | new scenes; objects = 64 |
| `raytracingdynamic` | PS5 Slim | não medido |  |  |  |  |  |
| `raytracingdynamic` | PS5 Pro | não medido |  |  |  |  |  |
| `raytracingdynamic` | llvmpipe (LLVM 19.1.7, 256 bits) | 1000,90 | 940,29 / 1403,96 | 29 | 28 | 36 | new scenes; objects = 64 |
| `raytracingdynamic.update` | PS5 Fat | 1,56 | 16,68 / 16,73 | 9 | 8 | 66 | updates; objects = 64 |
| `raytracingdynamic.update` | PS5 Slim | não medido |  |  |  |  |  |
| `raytracingdynamic.update` | PS5 Pro | não medido |  |  |  |  |  |
| `raytracingdynamic.update` | llvmpipe (LLVM 19.1.7, 256 bits) | 1018,03 | 1001,59 / 1544,85 | 27 | 20 | 36 | updates; objects = 64 |
| `raytracingdynamic.many` | PS5 Fat | 1,95 | 16,68 / 16,73 | 10 | 9 | 66 | new scenes; objects = 256 |
| `raytracingdynamic.many` | PS5 Slim | não medido |  |  |  |  |  |
| `raytracingdynamic.many` | PS5 Pro | não medido |  |  |  |  |  |
| `raytracingdynamic.many` | llvmpipe (LLVM 19.1.7, 256 bits) | 2804,67 | 2747,07 / 3329,10 | 31 | 49 | 36 | new scenes; objects = 256 |
| `raytracingdynamic.manyupdate` | PS5 Fat | 1,85 | 16,68 / 16,73 | 8 | 9 | 66 | updates; objects = 256 |
| `raytracingdynamic.manyupdate` | PS5 Slim | não medido |  |  |  |  |  |
| `raytracingdynamic.manyupdate` | PS5 Pro | não medido |  |  |  |  |  |
| `raytracingdynamic.manyupdate` | llvmpipe (LLVM 19.1.7, 256 bits) | 2032,65 | 2033,48 / 3021,05 | 23 | 24 | 36 | updates; objects = 256 |

## Sombras

| Cenário | Aparelho | GPU | Quadro (p50 / p99) | Primeira criação | Criação seguinte | Memória (MB) | O que rodou |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `raytracingshadows.none` | PS5 Fat | 1,42 | 16,68 / 16,73 | 5 | 5 | 112 | no shadows; rays_per_pixel = 0 |
| `raytracingshadows.none` | PS5 Slim | não medido |  |  |  |  |  |
| `raytracingshadows.none` | PS5 Pro | não medido |  |  |  |  |  |
| `raytracingshadows.none` | llvmpipe (LLVM 19.1.7, 256 bits) | 72,66 | 73,30 / 90,87 | 30 | 31 | 84 | no shadows; rays_per_pixel = 0 |
| `raytracingshadows.map` | PS5 Fat | 1,48 | 16,68 / 16,73 | 5 | 5 | 112 | a shadow map; rays_per_pixel = 0 |
| `raytracingshadows.map` | PS5 Slim | não medido |  |  |  |  |  |
| `raytracingshadows.map` | PS5 Pro | não medido |  |  |  |  |  |
| `raytracingshadows.map` | llvmpipe (LLVM 19.1.7, 256 bits) | 88,17 | 91,01 / 105,40 | 34 | 29 | 84 | a shadow map; rays_per_pixel = 0 |
| `raytracingshadows.soft` | PS5 Fat | 1,65 | 16,68 / 16,73 | 5 | 5 | 112 | a soft shadow map; rays_per_pixel = 0 |
| `raytracingshadows.soft` | PS5 Slim | não medido |  |  |  |  |  |
| `raytracingshadows.soft` | PS5 Pro | não medido |  |  |  |  |  |
| `raytracingshadows.soft` | llvmpipe (LLVM 19.1.7, 256 bits) | 119,27 | 123,40 / 137,14 | 33 | 34 | 84 | a soft shadow map; rays_per_pixel = 0 |
| `raytracingsoftshadows.hard` | PS5 Fat | 1,79 | 16,68 / 16,73 | 5 | 5 | 80 | a point; rays_per_pixel = 1 |
| `raytracingsoftshadows.hard` | PS5 Slim | não medido |  |  |  |  |  |
| `raytracingsoftshadows.hard` | PS5 Pro | não medido |  |  |  |  |  |
| `raytracingsoftshadows.hard` | llvmpipe (LLVM 19.1.7, 256 bits) | 153,42 | 155,65 / 201,56 | 26 | 25 | 52 | a point; rays_per_pixel = 1 |
| `raytracingsoftshadows` | PS5 Fat | 1,80 | 16,68 / 16,73 | 5 | 5 | 80 | 1 ray; rays_per_pixel = 1 |
| `raytracingsoftshadows` | PS5 Slim | não medido |  |  |  |  |  |
| `raytracingsoftshadows` | PS5 Pro | não medido |  |  |  |  |  |
| `raytracingsoftshadows` | llvmpipe (LLVM 19.1.7, 256 bits) | 176,31 | 172,67 / 266,91 | 23 | 18 | 52 | 1 ray; rays_per_pixel = 1 |
| `raytracingsoftshadows.eight` | PS5 Fat | 1,97 | 16,68 / 16,73 | 5 | 5 | 80 | 8 rays; rays_per_pixel = 8 |
| `raytracingsoftshadows.eight` | PS5 Slim | não medido |  |  |  |  |  |
| `raytracingsoftshadows.eight` | PS5 Pro | não medido |  |  |  |  |  |
| `raytracingsoftshadows.eight` | llvmpipe (LLVM 19.1.7, 256 bits) | 704,21 | 706,18 / 994,72 | 25 | 29 | 52 | 8 rays; rays_per_pixel = 8 |

## Reflexos

| Cenário | Aparelho | GPU | Quadro (p50 / p99) | Primeira criação | Criação seguinte | Memória (MB) | O que rodou |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `ssr` | PS5 Fat | 4,04 | 16,68 / 16,73 | 259 | 260 | 359 | the picture |
| `ssr` | PS5 Slim | não medido |  |  |  |  |  |
| `ssr` | PS5 Pro | não medido |  |  |  |  |  |
| `ssr` | llvmpipe (LLVM 19.1.7, 256 bits) | 400,90 | 402,96 / 467,65 | 715 | 625 | 216 | the picture |
| `raytracingreflections.sky` | PS5 Fat | 1,41 | 16,68 / 16,73 | 17 | 17 | 271 | the sky alone; bounces = 0; lines = 540; rays_per_pixel = 0 |
| `raytracingreflections.sky` | PS5 Slim | não medido |  |  |  |  |  |
| `raytracingreflections.sky` | PS5 Pro | não medido |  |  |  |  |  |
| `raytracingreflections.sky` | llvmpipe (LLVM 19.1.7, 256 bits) | 119,53 | 124,22 / 183,71 | 143 | 122 | 244 | the sky alone; bounces = 0; lines = 540; rays_per_pixel = 0 |
| `raytracingreflections.flat` | PS5 Fat | 1,56 | 16,68 / 16,73 | 17 | 17 | 271 | a flat mirror; bounces = 0; lines = 540; rays_per_pixel = 0 |
| `raytracingreflections.flat` | PS5 Slim | não medido |  |  |  |  |  |
| `raytracingreflections.flat` | PS5 Pro | não medido |  |  |  |  |  |
| `raytracingreflections.flat` | llvmpipe (LLVM 19.1.7, 256 bits) | 148,59 | 149,62 / 170,02 | 105 | 119 | 244 | a flat mirror; bounces = 0; lines = 540; rays_per_pixel = 0 |
| `raytracingreflections.picture` | PS5 Fat | 2,06 | 16,68 / 16,73 | 17 | 17 | 271 | the picture; bounces = 0; lines = 540; rays_per_pixel = 0 |
| `raytracingreflections.picture` | PS5 Slim | não medido |  |  |  |  |  |
| `raytracingreflections.picture` | PS5 Pro | não medido |  |  |  |  |  |
| `raytracingreflections.picture` | llvmpipe (LLVM 19.1.7, 256 bits) | 177,26 | 186,02 / 228,00 | 111 | 106 | 244 | the picture; bounces = 0; lines = 540; rays_per_pixel = 0 |
| `raytracingreflections.gaps` | PS5 Fat | 2,15 | 16,68 / 16,73 | 17 | 17 | 271 | the picture, then rays; bounces = 1; lines = 540; rays_per_pixel = 1 |
| `raytracingreflections.gaps` | PS5 Slim | não medido |  |  |  |  |  |
| `raytracingreflections.gaps` | PS5 Pro | não medido |  |  |  |  |  |
| `raytracingreflections.gaps` | llvmpipe (LLVM 19.1.7, 256 bits) | 290,00 | 297,00 / 382,23 | 116 | 111 | 244 | the picture, then rays; bounces = 1; lines = 540; rays_per_pixel = 1 |
| `raytracingreflections.most` | PS5 Fat | 2,34 | 16,68 / 16,73 | 17 | 17 | 271 | a ray tracing pipeline; bounces = 3; lines = 540; rays_per_pixel = 8 |
| `raytracingreflections.most` | PS5 Slim | não medido |  |  |  |  |  |
| `raytracingreflections.most` | PS5 Pro | não medido |  |  |  |  |  |
| `raytracingreflections.most` | llvmpipe (LLVM 19.1.7, 256 bits) | 860,82 | 878,04 / 1185,29 | 172 | 113 | 244 | a ray tracing pipeline; bounces = 3; lines = 540; rays_per_pixel = 8 |

## Vidro

| Cenário | Aparelho | GPU | Quadro (p50 / p99) | Primeira criação | Criação seguinte | Memória (MB) | O que rodou |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `raytracingrefractions.two` | PS5 Fat | 0,73 | 16,68 / 16,73 | 6 | 7 | 65 | glass; most_rays_per_pixel = 3 |
| `raytracingrefractions.two` | PS5 Slim | não medido |  |  |  |  |  |
| `raytracingrefractions.two` | PS5 Pro | não medido |  |  |  |  |  |
| `raytracingrefractions.two` | llvmpipe (LLVM 19.1.7, 256 bits) | 468,56 | 489,94 / 764,06 | 30 | 21 | 37 | glass; most_rays_per_pixel = 3 |
| `raytracingrefractions` | PS5 Fat | 0,81 | 16,68 / 16,73 | 7 | 6 | 65 | glass; most_rays_per_pixel = 8 |
| `raytracingrefractions` | PS5 Slim | não medido |  |  |  |  |  |
| `raytracingrefractions` | PS5 Pro | não medido |  |  |  |  |  |
| `raytracingrefractions` | llvmpipe (LLVM 19.1.7, 256 bits) | 940,90 | 882,97 / 1302,27 | 27 | 21 | 37 | glass; most_rays_per_pixel = 8 |
| `raytracingrefractions.many` | PS5 Fat | 1,00 | 16,68 / 16,73 | 6 | 6 | 65 | glass; most_rays_per_pixel = 32 |
| `raytracingrefractions.many` | PS5 Slim | não medido |  |  |  |  |  |
| `raytracingrefractions.many` | PS5 Pro | não medido |  |  |  |  |  |
| `raytracingrefractions.many` | llvmpipe (LLVM 19.1.7, 256 bits) | 1055,03 | 1028,20 / 1506,98 | 27 | 25 | 37 | glass; most_rays_per_pixel = 32 |

## Oclusão ambiente

| Cenário | Aparelho | GPU | Quadro (p50 / p99) | Primeira criação | Criação seguinte | Memória (MB) | O que rodou |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `ssao` | PS5 Fat | 6,07 | 16,68 / 16,73 | 20 | 20 | 188 | half resolution |
| `ssao` | PS5 Slim | não medido |  |  |  |  |  |
| `ssao` | PS5 Pro | não medido |  |  |  |  |  |
| `ssao` | llvmpipe (LLVM 19.1.7, 256 bits) | 231,09 | 220,14 / 291,16 | 87 | 72 | 61 | half resolution |
| `raytracingao.none` | PS5 Fat | 1,83 | 16,68 / 16,73 | 5 | 5 | 95 | nothing; rays_per_pixel = 0 |
| `raytracingao.none` | PS5 Slim | não medido |  |  |  |  |  |
| `raytracingao.none` | PS5 Pro | não medido |  |  |  |  |  |
| `raytracingao.none` | llvmpipe (LLVM 19.1.7, 256 bits) | 87,08 | 92,39 / 127,00 | 32 | 33 | 67 | nothing; rays_per_pixel = 0 |
| `raytracingao.picture` | PS5 Fat | 3,31 | 16,68 / 16,73 | 5 | 5 | 95 | the picture; rays_per_pixel = 0 |
| `raytracingao.picture` | PS5 Slim | não medido |  |  |  |  |  |
| `raytracingao.picture` | PS5 Pro | não medido |  |  |  |  |  |
| `raytracingao.picture` | llvmpipe (LLVM 19.1.7, 256 bits) | 213,93 | 218,24 / 323,14 | 37 | 37 | 67 | the picture; rays_per_pixel = 0 |
| `raytracingao.one` | PS5 Fat | 2,52 | 16,68 / 16,73 | 5 | 5 | 95 | 1 ray; rays_per_pixel = 1 |
| `raytracingao.one` | PS5 Slim | não medido |  |  |  |  |  |
| `raytracingao.one` | PS5 Pro | não medido |  |  |  |  |  |
| `raytracingao.one` | llvmpipe (LLVM 19.1.7, 256 bits) | 239,19 | 246,95 / 344,95 | 30 | 33 | 67 | 1 ray; rays_per_pixel = 1 |
| `raytracingao` | PS5 Fat | 2,63 | 16,68 / 16,73 | 5 | 5 | 95 | 4 rays; rays_per_pixel = 4 |
| `raytracingao` | PS5 Slim | não medido |  |  |  |  |  |
| `raytracingao` | PS5 Pro | não medido |  |  |  |  |  |
| `raytracingao` | llvmpipe (LLVM 19.1.7, 256 bits) | 416,09 | 411,92 / 1071,94 | 37 | 35 | 67 | 4 rays; rays_per_pixel = 4 |
| `raytracingao.sixteen` | PS5 Fat | 3,05 | 16,68 / 16,73 | 5 | 5 | 95 | 16 rays; rays_per_pixel = 16 |
| `raytracingao.sixteen` | PS5 Slim | não medido |  |  |  |  |  |
| `raytracingao.sixteen` | PS5 Pro | não medido |  |  |  |  |  |
| `raytracingao.sixteen` | llvmpipe (LLVM 19.1.7, 256 bits) | 870,71 | 873,05 / 1561,08 | 46 | 33 | 67 | 16 rays; rays_per_pixel = 16 |

## Luz rebatida

| Cenário | Aparelho | GPU | Quadro (p50 / p99) | Primeira criação | Criação seguinte | Memória (MB) | O que rodou |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `raytracinggi.one` | PS5 Fat | 3,33 | 16,68 / 16,73 | 6 | 6 | 145 | a filter; bounces = 1; paths_per_pixel = 1 |
| `raytracinggi.one` | PS5 Slim | não medido |  |  |  |  |  |
| `raytracinggi.one` | PS5 Pro | não medido |  |  |  |  |  |
| `raytracinggi.one` | llvmpipe (LLVM 19.1.7, 256 bits) | 540,11 | 542,83 / 663,30 | 274 | 88 | 109 | a filter; bounces = 1; paths_per_pixel = 1 |
| `raytracinggi` | PS5 Fat | 3,36 | 16,68 / 16,73 | 6 | 6 | 145 | a filter; bounces = 2; paths_per_pixel = 1 |
| `raytracinggi` | PS5 Slim | não medido |  |  |  |  |  |
| `raytracinggi` | PS5 Pro | não medido |  |  |  |  |  |
| `raytracinggi` | llvmpipe (LLVM 19.1.7, 256 bits) | 607,40 | 609,73 / 686,52 | 90 | 97 | 109 | a filter; bounces = 2; paths_per_pixel = 1 |

## Filtros

| Cenário | Aparelho | GPU | Quadro (p50 / p99) | Primeira criação | Criação seguinte | Memória (MB) | O que rodou |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `raytracingdenoiser` | PS5 Fat | 3,03 | 16,68 / 16,73 | 19 | 18 | 246 | shadows; rays_per_pixel = 1; signals = 3 |
| `raytracingdenoiser` | PS5 Slim | não medido |  |  |  |  |  |
| `raytracingdenoiser` | PS5 Pro | não medido |  |  |  |  |  |
| `raytracingdenoiser` | llvmpipe (LLVM 19.1.7, 256 bits) | 786,98 | 792,10 / 970,07 | 221 | 179 | 204 | shadows; rays_per_pixel = 1; signals = 3 |
| `raytracingdenoiser.gauss` | PS5 Fat | 1,59 | 16,68 / 16,73 | 19 | 18 | 246 | shadows; rays_per_pixel = 1; signals = 3 |
| `raytracingdenoiser.gauss` | PS5 Slim | não medido |  |  |  |  |  |
| `raytracingdenoiser.gauss` | PS5 Pro | não medido |  |  |  |  |  |
| `raytracingdenoiser.gauss` | llvmpipe (LLVM 19.1.7, 256 bits) | 544,10 | 511,44 / 685,90 | 196 | 192 | 204 | shadows; rays_per_pixel = 1; signals = 3 |
| `raytracingdenoiser.bilateral` | PS5 Fat | 2,36 | 16,68 / 16,73 | 19 | 19 | 246 | shadows; rays_per_pixel = 1; signals = 3 |
| `raytracingdenoiser.bilateral` | PS5 Slim | não medido |  |  |  |  |  |
| `raytracingdenoiser.bilateral` | PS5 Pro | não medido |  |  |  |  |  |
| `raytracingdenoiser.bilateral` | llvmpipe (LLVM 19.1.7, 256 bits) | 735,99 | 739,90 / 878,32 | 205 | 231 | 204 | shadows; rays_per_pixel = 1; signals = 3 |
| `raytracingdenoiser.open` | PS5 Fat | 3,10 | 16,68 / 16,73 | 19 | 19 | 246 | dark corners; rays_per_pixel = 1; signals = 3 |
| `raytracingdenoiser.open` | PS5 Slim | não medido |  |  |  |  |  |
| `raytracingdenoiser.open` | PS5 Pro | não medido |  |  |  |  |  |
| `raytracingdenoiser.open` | llvmpipe (LLVM 19.1.7, 256 bits) | 1016,16 | 1050,56 / 1328,75 | 231 | 225 | 204 | dark corners; rays_per_pixel = 1; signals = 3 |
| `raytracingdenoiser.mirrors` | PS5 Fat | 2,68 | 16,68 / 16,73 | 19 | 19 | 246 | reflections; rays_per_pixel = 1; signals = 3 |
| `raytracingdenoiser.mirrors` | PS5 Slim | não medido |  |  |  |  |  |
| `raytracingdenoiser.mirrors` | PS5 Pro | não medido |  |  |  |  |  |
| `raytracingdenoiser.mirrors` | llvmpipe (LLVM 19.1.7, 256 bits) | 839,34 | 823,52 / 978,22 | 199 | 210 | 204 | reflections; rays_per_pixel = 1; signals = 3 |

## Path tracing

| Cenário | Aparelho | GPU | Quadro (p50 / p99) | Primeira criação | Criação seguinte | Memória (MB) | O que rodou |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `pathtracing.one` | PS5 Fat | 0,82 | 16,68 / 16,73 | 13 | 13 | 61 | adding paths; bounces = 1; samples_per_pixel = 64 |
| `pathtracing.one` | PS5 Slim | não medido |  |  |  |  |  |
| `pathtracing.one` | PS5 Pro | não medido |  |  |  |  |  |
| `pathtracing.one` | llvmpipe (LLVM 19.1.7, 256 bits) | 310,85 | 317,47 / 1353,97 | 355 | 319 | 33 | adding paths; bounces = 1; samples_per_pixel = 64 |
| `pathtracing` | PS5 Fat | 1,82 | 16,68 / 16,72 | 13 | 13 | 61 | adding paths; bounces = 8; samples_per_pixel = 64 |
| `pathtracing` | PS5 Slim | não medido |  |  |  |  |  |
| `pathtracing` | PS5 Pro | não medido |  |  |  |  |  |
| `pathtracing` | llvmpipe (LLVM 19.1.7, 256 bits) | 1339,93 | 1349,03 / 2233,12 | 381 | 339 | 33 | adding paths; bounces = 8; samples_per_pixel = 64 |

## Cena híbrida

| Cenário | Aparelho | GPU | Quadro (p50 / p99) | Primeira criação | Criação seguinte | Memória (MB) | O que rodou |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `orbitalstation.room` | PS5 Fat | 4,21 | 16,68 / 16,74 | 324 | 33 | 470 | performance, 1080 lines; lines = 1080; rocks_drawn = 36; rocks_hidden = 3271 |
| `orbitalstation.room` | PS5 Slim | não medido |  |  |  |  |  |
| `orbitalstation.room` | PS5 Pro | não medido |  |  |  |  |  |
| `orbitalstation.room` | llvmpipe (LLVM 19.1.7, 256 bits) | 230,61 | 231,68 / 253,08 | 549 | 302 | 205 | performance, 1080 lines; lines = 1080; rocks_drawn = 418; rocks_hidden = 2788 |
| `orbitalstation.high` | PS5 Fat | 6,56 | 16,68 / 16,74 | 33 | 33 | 582 | high, 1440 lines; lines = 1440; rocks_drawn = 36; rocks_hidden = 3271 |
| `orbitalstation.high` | PS5 Slim | não medido |  |  |  |  |  |
| `orbitalstation.high` | PS5 Pro | não medido |  |  |  |  |  |
| `orbitalstation.high` | llvmpipe (LLVM 19.1.7, 256 bits) | 214,39 | 218,47 / 256,51 | 254 | 248 | 232 | high, 1440 lines; lines = 1440; rocks_drawn = 418; rocks_hidden = 2788 |
| `orbitalstation.balanced` | PS5 Fat | 5,87 | 16,68 / 16,73 | 82 | 82 | 568 | balanced, 1260 lines, ray shadows, and rays where the picture mirrors nothing; lines = 1260; rocks_drawn = 36; rocks_hidden = 3271 |
| `orbitalstation.balanced` | PS5 Slim | não medido |  |  |  |  |  |
| `orbitalstation.balanced` | PS5 Pro | não medido |  |  |  |  |  |
| `orbitalstation.balanced` | llvmpipe (LLVM 19.1.7, 256 bits) | 243,31 | 244,18 / 348,25 | 303 | 301 | 239 | balanced, 1260 lines, ray shadows, and rays where the picture mirrors nothing; lines = 1260; rocks_drawn = 418; rocks_hidden = 2788 |
| `orbitalstation.quality` | PS5 Fat | 12,98 | 16,68 / 16,74 | 85 | 84 | 820 | quality, 1440 lines, soft ray shadows, reflections and occlusion; lines = 1440; rocks_drawn = 36; rocks_hidden = 3271 |
| `orbitalstation.quality` | PS5 Slim | não medido |  |  |  |  |  |
| `orbitalstation.quality` | PS5 Pro | não medido |  |  |  |  |  |
| `orbitalstation.quality` | llvmpipe (LLVM 19.1.7, 256 bits) | 550,49 | 557,00 / 643,02 | 290 | 277 | 298 | quality, 1440 lines, soft ray shadows, reflections and occlusion; lines = 1440; rocks_drawn = 418; rocks_hidden = 2788 |
| `orbitalstation.extreme` | PS5 Fat | 26,54 | 33,36 / 33,42 | 86 | 86 | 1238 | extreme, 2160 lines, soft ray shadows, reflections, occlusion and bounced light; lines = 2160; rocks_drawn = 36; rocks_hidden = 3271 |
| `orbitalstation.extreme` | PS5 Slim | não medido |  |  |  |  |  |
| `orbitalstation.extreme` | PS5 Pro | não medido |  |  |  |  |  |
| `orbitalstation.extreme` | llvmpipe (LLVM 19.1.7, 256 bits) | 919,73 | 921,23 / 3594,73 | 358 | 359 | 403 | extreme, 2160 lines, soft ray shadows, reflections, occlusion and bounced light; lines = 2160; rocks_drawn = 418; rocks_hidden = 2788 |

## Tempo até a imagem do path tracing ficar pronta

| Cenário | Aparelho | Repetição | Amostras por pixel | GPU (s) | Total (s) |
| --- | --- | --- | --- | --- | --- |
| `pathtracing.one` | PS5 Fat | 1 | 64 | 0,05 | 1,00 |
| `pathtracing.one` | PS5 Fat | 2 | 64 | 0,05 | 1,03 |
| `pathtracing.one` | PS5 Fat | 3 | 64 | 0,05 | 1,02 |
| `pathtracing.one` | llvmpipe (LLVM 19.1.7, 256 bits) | 1 | 64 | 21,65 | 23,13 |
| `pathtracing.one` | llvmpipe (LLVM 19.1.7, 256 bits) | 2 | 64 | 20,93 | 22,24 |
| `pathtracing.one` | llvmpipe (LLVM 19.1.7, 256 bits) | 3 | 64 | 20,79 | 22,12 |
| `pathtracing` | PS5 Fat | 1 | 64 | 0,11 | 1,01 |
| `pathtracing` | PS5 Fat | 2 | 64 | 0,12 | 1,02 |
| `pathtracing` | PS5 Fat | 3 | 64 | 0,11 | 1,02 |
| `pathtracing` | llvmpipe (LLVM 19.1.7, 256 bits) | 1 | 64 | 92,00 | 93,08 |
| `pathtracing` | llvmpipe (LLVM 19.1.7, 256 bits) | 2 | 64 | 95,82 | 97,27 |
| `pathtracing` | llvmpipe (LLVM 19.1.7, 256 bits) | 3 | 64 | 66,18 | 67,51 |

## Memória entre criações

Nenhum cenário medido com mais de uma repetição terminou com mais memória do que antes.
