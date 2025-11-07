One of the most interesting parts of NVIDIA's CuTe library
is their layout algebra. It's really a fantastic bit of
compile-time shape computation, and it does a great job of
letting me entirely re-order weights in global memory so as
to improve copy efficiency, which is essential for low-latency
matmul kernels. 

This repo is my rough early attempt at building out some verison
of the functionality in the layout sub-library. It relies on plenty
of nightly features (in particular, I don't know how this would be
possible without `const` traits and generic const expressions).

In any case, `rustc` still doesn't have a native way of passing
addresss spaces down to LLVM, so e.g. the `addrspace(3)` SMEM
or `addrspace(7)` DSMEM or  `addrspace(6)` TMEM (see [mlir/Dialect/LLVMIR/NVVMOps.td](https://github.com/llvm/llvm-project/blob/83d60778c8dd304973733b17cc129ff2ed62c499/mlir/include/mlir/Dialect/LLVMIR/NVVMOps.td#L211)) to be inaccessible for the near future. 
