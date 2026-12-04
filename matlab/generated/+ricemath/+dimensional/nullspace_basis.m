function out = nullspace_basis(varargin)
% NULLSPACE_BASIS Call the C nullspace_basis function.
% Usage: out = ricemath.dimensional.nullspace_basis(vars)
% Inputs: coherent SI units for physical values; exact structs use C field names.
% Output: dimensionless real array or a struct with C field names.
% Errors: ricemath:dimensional:<kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    out = ricemath_dimensional_call('nullspace_basis', varargin{:});
end
