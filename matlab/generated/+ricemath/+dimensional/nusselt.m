function out = nusselt(varargin)
% NUSSELT Call the C nusselt function.
% Usage: out = ricemath.dimensional.nusselt(h, l, k)
% Inputs: coherent SI units for physical values; exact structs use C field names.
% Output: dimensionless real array or a struct with C field names.
% Errors: ricemath:dimensional:<kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    out = ricemath_dimensional_call('nusselt', varargin{:});
end
