function out = product_dimension(varargin)
% PRODUCT_DIMENSION Call the C product_dimension function.
% Usage: out = ricemath.dimensional.product_dimension(vars, exponents)
% Inputs: coherent SI units for physical values; exact structs use C field names.
% Output: dimensionless real array or a struct with C field names.
% Errors: ricemath:dimensional:<kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    out = ricemath_dimensional_call('product_dimension', varargin{:});
end
